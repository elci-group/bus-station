use tokio::process::Command;
use tracing::{info, warn};

pub async fn run_child_process(bus_address: &str, mut args: Vec<String>) -> anyhow::Result<()> {
    if args.is_empty() {
        warn!("No child process specified. Supervisor will just maintain D-Bus.");
        // Block forever since no child is specified
        tokio::signal::ctrl_c().await?;
        return Ok(());
    }

    let command_name = args.remove(0);
    let mut cmd = Command::new(&command_name);

    let is_chromium = command_name.contains("chrome")
        || command_name.contains("chromium")
        || command_name.contains("electron");

    if is_chromium {
        info!("Chromium-based process detected. Injecting compatibility flags.");
        cmd.arg("--disable-features=dbus")
           .arg("--disable-dev-shm-usage")
           .arg("--disable-software-rasterizer");
    }

    cmd.args(args);
    if !bus_address.is_empty() {
        cmd.env("DBUS_SESSION_BUS_ADDRESS", bus_address);
    }

    info!("Starting child process: {}", command_name);
    
    let mut child = cmd.spawn()?;
    
    // Wait for the child to finish
    let status = child.wait().await?;
    info!("Child process exited with status: {}", status);

    Ok(())
}
