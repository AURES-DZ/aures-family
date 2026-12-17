//! MQTT Client implementations for benchmarking

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use anyhow::{Context, Result};
use bytes::Bytes;
use rumqttc::{AsyncClient, MqttOptions, QoS, Transport, EventLoop};
use mqtt_glide::{Client, ClientOptions, QoS as GlideQoS};
use rusty_rtos_mqtt::{MqttClient as RtosClient, MqttClientConfig, QoS as RtosQoS};
use paho_mqtt as paho;
use tokio::sync::mpsc;
use tokio::time::sleep;
use tracing::{debug, info, warn, error};
use ulid::Ulid;
use cbor4ii::serde::to_vec;

use crate::metrics_collector::{MetricsCollector, LatencySample};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MqttClientType {
    Rumqttc,
    MqttGlide,
    RustyRtosMqtt,
    PahoMqtt,
}

#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub broker: String,
    pub client_type: MqttClientType,
    pub ca_cert: Option<String>,
    pub client_cert: Option<String>,
    pub client_key: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PublishResult {
    pub message_id: String,
    pub latency_ms: f64,
    pub success: bool,
    pub error: Option<String>,
}

pub trait MqttClient: Send + Sync {
    async fn connect(&mut self) -> Result<()>;
    async fn publish(&mut self, topic: &str, payload: &[u8], qos: u8) -> Result<PublishResult>;
    async fn subscribe(&mut self, topic: &str, qos: u8) -> Result<()>;
    async fn run_event_loop(&mut self, metrics: Arc<MetricsCollector>) -> Result<()>;
    fn client_type(&self) -> MqttClientType;
    async fn disconnect(&mut self) -> Result<()>;
}

pub fn create_client(config: ClientConfig, client_id: String, metrics: Arc<MetricsCollector>) -> Result<Box<dyn MqttClient>> {
    match config.client_type {
        MqttClientType::Rumqttc => Ok(Box::new(RumqttcClient::new(config, client_id, metrics)?)),
        MqttClientType::MqttGlide => Ok(Box::new(MqttGlideClient::new(config, client_id, metrics)?)),
        MqttClientType::RustyRtosMqtt => Ok(Box::new(RustyRtosMqttClient::new(config, client_id, metrics)?)),
        MqttClientType::PahoMqtt => Ok(Box::new(PahoMqttClient::new(config, client_id, metrics)?)),
    }
}

/// Rumqttc implementation
pub struct RumqttcClient {
    client: AsyncClient,
    event_loop: EventLoop,
    client_id: String,
    metrics: Arc<MetricsCollector>,
    pending: Arc<tokio::sync::Mutex<HashMap<u16, Instant>>>,
}

impl RumqttcClient {
    pub fn new(config: ClientConfig, client_id: String, metrics: Arc<MetricsCollector>) -> Result<Self> {
        let mut opts = MqttOptions::new(&client_id, parse_host(&config.broker)?, parse_port(&config.broker)?);
        opts.set_keep_alive(Duration::from_secs(30));
        opts.set_clean_start(false);
        opts.set_session_expiry_interval(604800);

        // TLS config
        if config.broker.starts_with("mqtts://") {
            let transport = Transport::Tls(rumqttc::TlsConfiguration::Simple);
            opts.set_transport(transport);
        }

        let (client, event_loop) = AsyncClient::new(opts, 100);
        
        Ok(Self {
            client,
            event_loop,
            client_id,
            metrics,
            pending: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        })
    }
}

impl MqttClient for RumqttcClient {
    async fn connect(&mut self) -> Result<()> {
        info!("Rumqttc connecting: {}", self.client_id);
        // Connection happens automatically on first use
        Ok(())
    }

    #[instrument(skip(self))]
    async fn publish(&mut self, topic: &str, payload: &[u8], qos: u8) -> Result<PublishResult> {
        let msg_id = Ulid::new().to_string();
        let start = Instant::now();
        
        let qos = match qos {
            0 => QoS::AtMostOnce,
            1 => QoS::AtLeastOnce,
            _ => QoS::AtLeastOnce,
        };

        let token = self.client.publish(topic, qos, false, payload).await?;
        
        // Wait for PUBACK if QoS 1
        if qos == QoS::AtLeastOnce {
            token.await?;
        }

        let latency = start.elapsed().as_secs_f64() * 1000.0;
        self.metrics.record_publish(latency, true).await;

        Ok(PublishResult {
            message_id: msg_id,
            latency_ms: latency,
            success: true,
            error: None,
        })
    }

    async fn subscribe(&mut self, topic: &str, qos: u8) -> Result<()> {
        let qos = match qos {
            0 => QoS::AtMostOnce,
            1 => QoS::AtLeastOnce,
            _ => QoS::AtLeastOnce,
        };
        self.client.subscribe(topic, qos).await?;
        Ok(())
    }

    async fn run_event_loop(&mut self, _metrics: Arc<MetricsCollector>) -> Result<()> {
        loop {
            match self.event_loop.poll().await {
                Ok(event) => {
                    debug!("Rumqttc event: {:?}", event);
                }
                Err(e) => {
                    warn!("Rumqttc event loop error: {}", e);
                    sleep(Duration::from_secs(1)).await;
                }
            }
        }
    }

    fn client_type(&self) -> MqttClientType {
        MqttClientType::Rumqttc
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.client.disconnect().await?;
        Ok(())
    }
}

/// Mqtt-Glide implementation
pub struct MqttGlideClient {
    client: Client,
    client_id: String,
    metrics: Arc<MetricsCollector>,
}

impl MqttGlideClient {
    pub fn new(config: ClientConfig, client_id: String, metrics: Arc<MetricsCollector>) -> Result<Self> {
        let mut opts = ClientOptions::new();
        opts.set_client_id(client_id.clone());
        opts.set_broker(&config.broker)?;
        opts.set_keep_alive(30);
        opts.set_clean_start(false);
        opts.set_session_expiry_interval(604800);

        let client = Client::new(opts);
        
        Ok(Self {
            client,
            client_id,
            metrics,
        })
    }
}

impl MqttClient for MqttGlideClient {
    async fn connect(&mut self) -> Result<()> {
        info!("Mqtt-Glide connecting: {}", self.client_id);
        self.client.connect().await?;
        Ok(())
    }

    #[instrument(skip(self))]
    async fn publish(&mut self, topic: &str, payload: &[u8], qos: u8) -> Result<PublishResult> {
        let msg_id = Ulid::new().to_string();
        let start = Instant::now();
        
        let qos = match qos {
            0 => GlideQoS::AtMostOnce,
            1 => GlideQoS::AtLeastOnce,
            _ => GlideQoS::AtLeastOnce,
        };

        self.client.publish(topic, qos, payload).await?;

        let latency = start.elapsed().as_secs_f64() * 1000.0;
        self.metrics.record_publish(latency, true).await;

        Ok(PublishResult {
            message_id: msg_id,
            latency_ms: latency,
            success: true,
            error: None,
        })
    }

    async fn subscribe(&mut self, topic: &str, qos: u8) -> Result<()> {
        let qos = match qos {
            0 => GlideQoS::AtMostOnce,
            1 => GlideQoS::AtLeastOnce,
            _ => GlideQoS::AtLeastOnce,
        };
        self.client.subscribe(topic, qos).await?;
        Ok(())
    }

    async fn run_event_loop(&mut self, _metrics: Arc<MetricsCollector>) -> Result<()> {
        // Mqtt-Glide handles events internally
        loop {
            sleep(Duration::from_secs(1)).await;
        }
    }

    fn client_type(&self) -> MqttClientType {
        MqttClientType::MqttGlide
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.client.disconnect().await?;
        Ok(())
    }
}

/// Rusty RTOS MQTT implementation
pub struct RustyRtosMqttClient {
    client: RtosClient,
    client_id: String,
    metrics: Arc<MetricsCollector>,
}

impl RustyRtosMqttClient {
    pub fn new(config: ClientConfig, client_id: String, metrics: Arc<MetricsCollector>) -> Result<Self> {
        let mut cfg = MqttClientConfig::new();
        cfg.client_id = client_id.clone().into_bytes();
        cfg.broker = config.broker.clone();
        cfg.port = parse_port(&config.broker)? as u16;
        cfg.keep_alive = 30;
        cfg.clean_start = false;
        cfg.session_expiry_interval = 604800;

        let client = RtosClient::new(cfg);
        
        Ok(Self {
            client,
            client_id,
            metrics,
        })
    }
}

impl MqttClient for RustyRtosMqttClient {
    async fn connect(&mut self) -> Result<()> {
        info!("RustyRtosMqtt connecting: {}", self.client_id);
        self.client.connect().await?;
        Ok(())
    }

    #[instrument(skip(self))]
    async fn publish(&mut self, topic: &str, payload: &[u8], qos: u8) -> Result<PublishResult> {
        let msg_id = Ulid::new().to_string();
        let start = Instant::now();
        
        let qos = match qos {
            0 => RtosQoS::AtMostOnce,
            1 => RtosQoS::AtLeastOnce,
            _ => RtosQoS::AtLeastOnce,
        };

        self.client.publish(topic, qos, payload).await?;

        let latency = start.elapsed().as_secs_f64() * 1000.0;
        self.metrics.record_publish(latency, true).await;

        Ok(PublishResult {
            message_id: msg_id,
            latency_ms: latency,
            success: true,
            error: None,
        })
    }

    async fn subscribe(&mut self, topic: &str, qos: u8) -> Result<()> {
        let qos = match qos {
            0 => RtosQoS::AtMostOnce,
            1 => RtosQoS::AtLeastOnce,
            _ => RtosQoS::AtLeastOnce,
        };
        self.client.subscribe(topic, qos).await?;
        Ok(())
    }

    async fn run_event_loop(&mut self, _metrics: Arc<MetricsCollector>) -> Result<()> {
        loop {
            self.client.yield_().await?;
            sleep(Duration::from_millis(100)).await;
        }
    }

    fn client_type(&self) -> MqttClientType {
        MqttClientType::RustyRtosMqtt
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.client.disconnect().await?;
        Ok(())
    }
}

/// Paho MQTT implementation (reference)
pub struct PahoMqttClient {
    client: paho::AsyncClient,
    client_id: String,
    metrics: Arc<MetricsCollector>,
}

impl PahoMqttClient {
    pub fn new(config: ClientConfig, client_id: String, metrics: Arc<MetricsCollector>) -> Result<Self> {
        let create_opts = paho::CreateOptionsBuilder::new()
            .server_uri(&config.broker)
            .client_id(&client_id)
            .finalize();

        let client = paho::AsyncClient::new(create_opts)?;

        let conn_opts = paho::ConnectOptionsBuilder::new()
            .keep_alive_interval(Duration::from_secs(30))
            .clean_start(false)
            .session_expiry_interval(604800)
            .finalize();

        // Note: TLS config would go here for mqtts://
        
        Ok(Self {
            client,
            client_id,
            metrics,
        })
    }
}

impl MqttClient for PahoMqttClient {
    async fn connect(&mut self) -> Result<()> {
        info!("Paho MQTT connecting: {}", self.client_id);
        self.client.connect(None).await?;
        Ok(())
    }

    #[instrument(skip(self))]
    async fn publish(&mut self, topic: &str, payload: &[u8], qos: u8) -> Result<PublishResult> {
        let msg_id = Ulid::new().to_string();
        let start = Instant::now();
        
        let msg = paho::Message::new(topic, payload, qos as i32);
        let token = self.client.publish(msg);
        token.await?;

        let latency = start.elapsed().as_secs_f64() * 1000.0;
        self.metrics.record_publish(latency, true).await;

        Ok(PublishResult {
            message_id: msg_id,
            latency_ms: latency,
            success: true,
            error: None,
        })
    }

    async fn subscribe(&mut self, topic: &str, qos: u8) -> Result<()> {
        self.client.subscribe(topic, qos as i32).await?;
        Ok(())
    }

    async fn run_event_loop(&mut self, _metrics: Arc<MetricsCollector>) -> Result<()> {
        loop {
            sleep(Duration::from_secs(1)).await;
        }
    }

    fn client_type(&self) -> MqttClientType {
        MqttClientType::PahoMqtt
    }

    async fn disconnect(&mut self) -> Result<()> {
        self.client.disconnect(None).await?;
        Ok(())
    }
}

fn parse_host(broker: &str) -> Result<String> {
    let url = broker.strip_prefix("mqtt://")
        .or_else(|| broker.strip_prefix("mqtts://"))
        .unwrap_or(broker);
    let host = url.split(':').next().unwrap_or("localhost");
    Ok(host.to_string())
}

fn parse_port(broker: &str) -> Result<u16> {
    let url = broker.strip_prefix("mqtt://")
        .or_else(|| broker.strip_prefix("mqtts://"))
        .unwrap_or(broker);
    let parts: Vec<&str> = url.split(':').collect();
    if parts.len() > 1 {
        Ok(parts[1].parse()?)
    } else if broker.starts_with("mqtts://") {
        Ok(8883)
    } else {
        Ok(1883)
    }
}