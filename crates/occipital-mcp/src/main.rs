use std::sync::Arc;

use anyhow::Result;
use occipital::{Config, Engine};
use serde_json::json;
use tokio::sync::Mutex;
use tracing::info;

mod dispatch;
mod slm_relay;
mod tools;
mod transport;

use slm_relay::{McpProfile, SlmBrowseState};
use transport::StdioTransport;

/// occipital-mcp — MCP-over-stdio server exposing the Occipital web tool surface
/// (`--profile=full`: 10 tools; `--profile=slm`: 2 compact SLM verbs `web_search` + `web_read`).
#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_writer(std::io::stderr) // stdout is reserved for JSON-RPC; logs → stderr
        .init();

    let cli_args: Vec<String> = std::env::args().collect();
    let env_prof = std::env::var("OCCIPITAL_MCP_PROFILE").ok();
    let profile = McpProfile::from_args_and_env(&cli_args, env_prof.as_deref())
        .map_err(|e| anyhow::anyhow!(e))?;

    let config = Config::from_env()?;
    let engine = Arc::new(Engine::from_config(&config)?);
    let browse = Arc::new(Mutex::new(SlmBrowseState::default()));
    info!(
        tier = ?config.tier(),
        profile = ?profile,
        provider = %engine.provider_name(),
        "occipital-mcp starting"
    );

    if engine.auto_curation() {
        let e = Arc::clone(&engine);
        let interval = config.curate.auto_interval_secs;
        info!(interval, "auto-distill sweep enabled");
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(interval)).await;
                match e.auto_distill_tick().await {
                    Ok(Some(r)) => info!(
                        distilled = r.distilled.len(),
                        failed = r.failed.len(),
                        remaining = r.remaining,
                        "auto-distill sweep"
                    ),
                    Ok(None) => {}
                    Err(err) => tracing::warn!("auto-distill sweep failed: {err}"),
                }
            }
        });
    }

    let mut transport = StdioTransport::new();
    let mut initialized = false;

    // Handle `initialize` and `ping` inside the main frame loop (`initialized` guard)
    // so Antigravity CLI's `server/discover` probe before `initialize` succeeds cleanly.
    loop {
        match transport.read().await {
            Err(e) => {
                if e.to_string().contains("EOF") {
                    break; // client disconnected cleanly
                }
                tracing::error!("transport error: {e}");
                break;
            }
            Ok(msg) => {
                // Notifications carry no "id" — never respond to them.
                let is_notification = msg.get("id").is_none()
                    || msg["id"].is_null()
                    || msg["method"]
                        .as_str()
                        .is_some_and(|m| m.starts_with("notifications/"));
                if is_notification {
                    continue;
                }

                let method = msg["method"].as_str().unwrap_or("");
                let resp = match method {
                    "initialize" => {
                        initialized = true;
                        dispatch::handle_initialize(&msg)
                    }
                    "ping" => json!({
                        "jsonrpc": "2.0",
                        "id": msg["id"],
                        "result": {}
                    }),
                    _ if !initialized => dispatch::method_not_found(&msg),
                    "tools/list" => dispatch::tools_list_for_profile(&msg, profile),
                    "tools/call" => {
                        dispatch::dispatch_tool_for_profile(
                            msg,
                            Arc::clone(&engine),
                            profile,
                            Arc::clone(&browse),
                        )
                        .await
                    }
                    _ => dispatch::method_not_found(&msg),
                };
                transport.write(&resp).await?;
            }
        }
    }

    info!("occipital-mcp exiting");
    Ok(())
}
