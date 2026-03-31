pub mod bus;
pub mod classifier;
pub mod rerouter;
pub mod runtime;
pub mod stub;

use std::env;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize structured JSON logging
    let subscriber = FmtSubscriber::builder()
        .json()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");

    info!(event = "startup", message = "🚌 bus-station: D-Bus fault-tolerant abstraction and rerouting layer ✨");
    info!(event = "startup", message = "🚀 Starting supervisor...");

    // Determine the arguments to run the child process
    let mut args: Vec<String> = env::args().collect();
    args.remove(0); // Remove binary name

    // If using "--" to delimit args, drop it
    if !args.is_empty() && args[0] == "--" {
        args.remove(0);
    }

    // Step 1: Ensure X server
    runtime::xserver::ensure_x_server().await?;

    // Step 1.5: Start eBPF Monitor
    runtime::ebpf::start_ebpf_monitor().await?;

    // Step 2: Start D-Bus abstraction in background
    let bus_address = runtime::supervisor::start_supervisor().await?;

    // Step 3: Run child process
    runtime::child::run_child_process(&bus_address, args).await?;

    Ok(())
}
