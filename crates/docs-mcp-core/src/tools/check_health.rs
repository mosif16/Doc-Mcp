use std::sync::Arc;

use anyhow::Result;
use serde::Deserialize;
use serde_json::json;

use crate::state::{AppContext, ToolDefinition, ToolHandler, ToolResponse};
use crate::tools::{parse_args, text_response, wrap_handler};
use multi_provider_client::types::ProviderType;

#[derive(Debug, Deserialize)]
struct Args {
    /// Optional provider to check. If not specified, checks all providers.
    #[serde(default)]
    provider: Option<String>,
}

pub fn definition() -> (ToolDefinition, ToolHandler) {
    let definition = ToolDefinition {
        name: "check_health".to_string(),
        description: "Check the health status of documentation providers. Returns current availability, performance metrics, and any error states for each provider.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "provider": {
                    "type": "string",
                    "description": "Optional provider to check (e.g., 'apple', 'rust', 'telegram'). If not specified, checks all providers.",
                    "enum": [
                        "apple",
                        "telegram",
                        "ton",
                        "cocoon",
                        "rust",
                        "mdn",
                        "web_frameworks",
                        "mlx",
                        "huggingface",
                        "quicknode",
                        "claude_agent_sdk",
                        "vertcoin",
                        "cuda"
                    ]
                }
            },
            "additionalProperties": false
        }),
        input_examples: Some(vec![
            json!({}),
            json!({"provider": "apple"}),
            json!({"provider": "rust"}),
        ]),
        allowed_callers: None,
    };

    let handler = wrap_handler(handle_check_health);
    (definition, handler)
}

async fn handle_check_health(context: Arc<AppContext>, value: serde_json::Value) -> Result<ToolResponse> {
    let args: Args = parse_args(value)?;

    let health_results = if let Some(provider_name) = args.provider {
        let provider = parse_provider(&provider_name)?;
        let health = context.health.check_provider(provider).await;
        vec![(provider, health)]
    } else {
        let all_health = context.health.check_all_providers().await;
        all_health.into_iter().collect()
    };

    let mut lines = Vec::new();
    lines.push("# Provider Health Status".to_string());
    lines.push("".to_string());

    for (provider, health) in &health_results {
        let status_emoji = match health.status {
            crate::health::HealthStatus::Healthy => "✅",
            crate::health::HealthStatus::Degraded => "⚠️",
            crate::health::HealthStatus::Unhealthy => "❌",
            crate::health::HealthStatus::Unknown => "❓",
        };

        lines.push(format!("## {} {}", status_emoji, provider.name()));
        lines.push(format!("- Status: {:?}", health.status));

        if let Some(response_time) = health.response_time_ms {
            lines.push(format!("- Response time: {}ms", response_time));
        }

        lines.push(format!("- Last checked: {}", health.last_check));

        if let Some(error) = &health.error {
            lines.push(format!("- Error: {}", error));
        }

        lines.push("".to_string());
    }

    // Calculate summary
    let total = health_results.len();
    let healthy = health_results.iter().filter(|(_, h)| matches!(h.status, crate::health::HealthStatus::Healthy)).count();
    let degraded = health_results.iter().filter(|(_, h)| matches!(h.status, crate::health::HealthStatus::Degraded)).count();
    let unhealthy = health_results.iter().filter(|(_, h)| matches!(h.status, crate::health::HealthStatus::Unhealthy)).count();

    lines.push("---".to_string());
    lines.push(format!("**Summary:** {}/{} providers healthy", healthy, total));
    if degraded > 0 {
        lines.push(format!("- {} degraded", degraded));
    }
    if unhealthy > 0 {
        lines.push(format!("- {} unhealthy", unhealthy));
    }

    let metadata = json!({
        "total": total,
        "healthy": healthy,
        "degraded": degraded,
        "unhealthy": unhealthy,
        "providers": health_results.iter().map(|(provider, health)| {
            json!({
                "provider": provider.name(),
                "status": format!("{:?}", health.status),
                "responseTimeMs": health.response_time_ms,
                "lastCheck": health.last_check.to_string(),
                "error": health.error
            })
        }).collect::<Vec<_>>()
    });

    Ok(text_response(lines).with_metadata(metadata))
}

fn parse_provider(name: &str) -> Result<ProviderType> {
    match name.to_lowercase().as_str() {
        "apple" => Ok(ProviderType::Apple),
        "telegram" => Ok(ProviderType::Telegram),
        "ton" => Ok(ProviderType::TON),
        "cocoon" => Ok(ProviderType::Cocoon),
        "rust" => Ok(ProviderType::Rust),
        "mdn" => Ok(ProviderType::Mdn),
        "web_frameworks" | "webframeworks" => Ok(ProviderType::WebFrameworks),
        "mlx" => Ok(ProviderType::Mlx),
        "huggingface" | "hf" => Ok(ProviderType::HuggingFace),
        "quicknode" => Ok(ProviderType::QuickNode),
        "claude_agent_sdk" | "claudeagentsdk" => Ok(ProviderType::ClaudeAgentSdk),
        "vertcoin" => Ok(ProviderType::Vertcoin),
        "cuda" => Ok(ProviderType::Cuda),
        _ => Err(anyhow::anyhow!("Unknown provider: {}", name)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_provider() {
        assert!(matches!(parse_provider("apple"), Ok(ProviderType::Apple)));
        assert!(matches!(parse_provider("rust"), Ok(ProviderType::Rust)));
        assert!(matches!(parse_provider("telegram"), Ok(ProviderType::Telegram)));
        assert!(parse_provider("invalid").is_err());
    }
}
