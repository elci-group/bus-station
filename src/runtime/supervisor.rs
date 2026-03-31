use crate::classifier::error::classify_error;
use crate::rerouter::decision::decide_action;
use crate::stub::login1::LoginManagerStub;
use tracing::{info, warn};
use zbus::connection::Builder;

pub async fn start_supervisor() -> anyhow::Result<String> {
    let mut retry_count = 0;
    loop {
        match connect_to_bus().await {
            Ok(_conn) => {
                info!(event = "dbus_connect", message = "✅ Connected to real D-Bus session bus. Serving login1 stub.");
                
                // Spawn background task to keep connection alive
                tokio::spawn(async move {
                    // Keep the connection alive
                    let _ = tokio::signal::ctrl_c().await;
                });

                // Return the existing session bus address if available, or just empty so child uses default
                return Ok(std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_else(|_| "".to_string()));
            }
            Err(e) => {
                let failure = classify_error(&e);
                let action = decide_action(&failure);
                
                warn!(
                    event = "dbus_fallback", 
                    error = %e,
                    failure_class = ?failure,
                    action = ?action,
                    message = "⚠️ No session bus found. Applying fallback routing strategy."
                );

                match action {
                    crate::rerouter::decision::RouteAction::RedirectToStub => {
                        let virtual_bus = crate::bus::r#virtual::VirtualBus::new();
                        virtual_bus.start().await?;
                        return Ok("unix:path=/tmp/bus-station-virtual".to_string());
                    }
                    crate::rerouter::decision::RouteAction::RouteToNull => {
                        crate::bus::null::NullBus::setup_env();
                        return Ok("/dev/null".to_string());
                    }
                    crate::rerouter::decision::RouteAction::PassThrough => {
                        let proxy = crate::bus::proxy::ProxyBus::new();
                        proxy.run().await?;
                        return Ok(std::env::var("DBUS_SESSION_BUS_ADDRESS").unwrap_or_else(|_| "".to_string()));
                    }
                    crate::rerouter::decision::RouteAction::RetryWithBackoff => {
                        if retry_count >= 3 {
                            warn!("Max retries reached for D-Bus connection. Routing to null.");
                            crate::bus::null::NullBus::setup_env();
                            return Ok("/dev/null".to_string());
                        }
                        retry_count += 1;
                        let backoff = std::time::Duration::from_secs(2u64.pow(retry_count as u32));
                        warn!("Retrying in {:?}...", backoff);
                        tokio::time::sleep(backoff).await;
                        continue;
                    }
                }
            }
        }
    }
}

async fn connect_to_bus() -> zbus::Result<zbus::Connection> {
    Builder::session()?
        .name("org.freedesktop.login1")?
        .serve_at("/org/freedesktop/login1", LoginManagerStub)?
        .build()
        .await
}
