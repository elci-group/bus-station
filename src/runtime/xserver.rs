use std::env;
use tokio::process::Command;
use tracing::{info, warn};

pub async fn ensure_x_server() -> anyhow::Result<()> {
    if env::var("DISPLAY").is_ok() {
        info!("X server detected (DISPLAY is set).");
        return Ok(());
    }

    warn!("DISPLAY not set. Attempting to start Xvfb on :99...");

    // Spawn Xvfb in the background
    let child = Command::new("Xvfb")
        .args([":99", "-screen", "0", "1280x720x24"])
        .spawn();

    match child {
        Ok(_) => {
            unsafe {
                env::set_var("DISPLAY", ":99");
            }
            info!("Successfully started Xvfb and set DISPLAY=:99");
            // Give Xvfb a moment to initialize
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            Ok(())
        }
        Err(e) => {
            warn!("Failed to start Xvfb (is it installed?): {}. Proceeding without GUI support.", e);
            // It's not a fatal error, just degradation
            Ok(())
        }
    }
}
