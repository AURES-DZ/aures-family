// Build script for UniFFI code generation

fn main() {
    // Tell cargo to rerun if the UDL file changes
    println!("cargo:rerun-if-changed=src/aures.udl");

    // Generate UniFFI bindings
    uniffi_build::generate_scaffolding("src/aures.udl").unwrap();
}
