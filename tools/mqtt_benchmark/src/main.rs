//! AURES MQTT Benchmark Suite
//! 
//! Compares 3 MQTT 5 clients: rumqttc, mqtt-glide, rusty_rtos_mqtt
//! Metrics: throughput (msg/s), latency (p50/p95/p99), memory, CPU
//! Scenarios: single, 100, 1000 clients, jitter, reconnect storms
//! CI regression gate: >10% throughput drop OR >20% p99 latency increase = FAIL

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use anyhow::{Context, Result};
use clap::Parser;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};
use tracing::{info, warn, error, instrument};

mod clients;
mod scenarios;
mod metrics_collector;
mod report;

use clients::{MqttClient, MqttClientType, ClientConfig};
use scenarios::{Scenario, ScenarioConfig, ScenarioResult};
use metrics_collector::{MetricsCollector, AggregatedMetrics};
use report::{BenchmarkReport, RegressionGate};

#[derive(Parser, Debug)]
#[command(name = "aures-mqtt-benchmark")]
#[command(about = "MQTT 5 client benchmark suite for AURES-FAMILY")]
struct Args {
    /// Broker address (e.g., mqtt://localhost:1883 or mqtts://localhost:8883)
    #[arg(short, long, default_value = "mqtt://localhost:1883")]
    broker: String,

    /// Scenarios to run (comma-separated: single,hundred,thousand,jitter,reconnect)
    #[arg(short, long, default_value = "single,hundred,thousand,jitter,reconnect")]
    scenarios: String,

    /// Clients per scenario (overrides scenario defaults)
    #[arg(short, long)]
    clients: Option<usize>,

    /// Duration per scenario in seconds
    #[arg(short, long, default_value = "30")]
    duration: u64,

    /// Message size in bytes
    #[arg(long, default_value = "512")]
    msg_size: usize,

    /// QoS level (0 or 1)
    #[arg(long, default_value = "1")]
    qos: u8,

    /// Output JSON report path
    #[arg(short, long, default_value = "benchmark-report.json")]
    output: String,

    /// Baseline report path for regression comparison
    #[arg(long)]
    baseline: Option<String>,

    /// Regression threshold: throughput drop %
    #[arg(long, default_value = "10")]
    throughput_threshold: f64,

    /// Regression threshold: p99 latency increase %
    #[arg(long, default_value = "20")]
    latency_threshold: f64,

    /// TLS CA cert path (for mqtts://)
    #[arg(long)]
    ca_cert: Option<String>,

    /// Client cert path (for mqtts:// mutual auth)
    #[arg(long)]
    client_cert: Option<String>,

    /// Client key path (for mqtts:// mutual auth)
    #[arg(long)]
    client_key: Option<String>,

    /// Verbose logging
    #[arg(short, long)]
    verbose: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BenchmarkConfig {
    broker: String,
    scenarios: Vec<String>,
    clients_override: Option<usize>,
    duration_secs: u64,
    msg_size: usize,
    qos: u8,
    ca_cert: Option<String>,
    client_cert: Option<String>,
    client_key: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize tracing
    let filter = if args.verbose { "debug" } else { "info" };
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();

    info!("Starting AURES MQTT Benchmark Suite");
    info!("Broker: {}", args.broker);
    info!("Scenarios: {}", args.scenarios);

    let config = BenchmarkConfig {
        broker: args.broker.clone(),
        scenarios: args.scenarios.split(',').map(|s| s.trim().to_string()).collect(),
        clients_override: args.clients,
        duration_secs: args.duration,
        msg_size: args.msg_size,
        qos: args.qos,
        ca_cert: args.ca_cert.clone(),
        client_cert: args.client_cert.clone(),
        client_key: args.client_key.clone(),
    };

    // Initialize clients
    let client_types = vec![
        MqttClientType::Rumqttc,
        MqttClientType::MqttGlide,
        MqttClientType::RustyRtosMqtt,
    ];

    let mut all_results = HashMap::new();

    for client_type in client_types {
        info!("=== Testing client: {:?} ===", client_type);
        
        let client_config = ClientConfig {
            broker: config.broker.clone(),
            client_type,
            ca_cert: config.ca_cert.clone(),
            client_cert: config.client_cert.clone(),
            client_key: config.client_key.clone(),
        };

        let mut client_results = HashMap::new();

        for scenario_name in &config.scenarios {
            let scenario = Scenario::from_name(scenario_name)
                .with_context(|| format!("Unknown scenario: {}", scenario_name))?;

            let scenario_config = ScenarioConfig {
                client_config: client_config.clone(),
                num_clients: config.clients_override.unwrap_or(scenario.default_clients()),
                duration: Duration::from_secs(config.duration_secs),
                msg_size: config.msg_size,
                qos: config.qos,
            };

            info!("Running scenario: {} with {} clients for {}s", 
                  scenario_name, scenario_config.num_clients, config.duration_secs);

            match timeout(
                Duration::from_secs(config.duration_secs + 30),
                scenario.run(scenario_config)
            ).await {
                Ok(Ok(result)) => {
                    info!("Scenario {} completed: {:?}", scenario_name, result.summary());
                    client_results.insert(scenario_name.clone(), result);
                }
                Ok(Err(e)) => {
                    error!("Scenario {} failed: {}", scenario_name, e);
                    client_results.insert(scenario_name.clone(), ScenarioResult::error(e.to_string()));
                }
                Err(_) => {
                    error!("Scenario {} timed out", scenario_name);
                    client_results.insert(scenario_name.clone(), ScenarioResult::error("timeout".to_string()));
                }
            }

            // Brief pause between scenarios
            sleep(Duration::from_secs(2)).await;
        }

        all_results.insert(client_type, client_results);
    }

    // Generate report
    let report = BenchmarkReport::new(all_results, config.clone());
    let json = serde_json::to_string_pretty(&report)?;
    
    // Write output
    tokio::fs::write(&args.output, &json).await
        .with_context(|| format!("Failed to write report to {}", args.output))?;
    
    info!("Report written to: {}", args.output);

    // Print summary
    println!("\n{}", report.summary_table());

    // Regression check if baseline provided
    if let Some(baseline_path) = &args.baseline {
        info!("Checking regression against baseline: {}", baseline_path);
        let baseline_json = tokio::fs::read_to_string(baseline_path).await
            .with_context(|| format!("Failed to read baseline: {}", baseline_path))?;
        let baseline: BenchmarkReport = serde_json::from_str(&baseline_json)?;
        
        let gate = RegressionGate::new(
            args.throughput_threshold,
            args.latency_threshold,
        );
        
        let regression_result = gate.check(&baseline, &report);
        
        if regression_result.has_regression {
            error!("REGRESSION DETECTED:");
            for msg in &regression_result.messages {
                error!("  {}", msg);
            }
            std::process::exit(1);
        } else {
            info!("No regression detected (within thresholds)");
        }
    }

    Ok(())
}