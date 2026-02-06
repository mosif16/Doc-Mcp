use std::sync::Arc;

use anyhow::Result;
use serde::Deserialize;
use serde_json::json;

use crate::{
    markdown,
    services::health::{self, HealthStatus},
    state::{AppContext, ToolDefinition, ToolHandler, ToolResponse},
    tools::{parse_args, text_response, wrap_handler},
};
use multi_provider_client::types::ProviderType;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckHealthArgs {
    #[serde(default)]
    provider: Option<String>,
}

pub fn definition() -> (ToolDefinition, ToolHandler) {
    (
        ToolDefinition {
            name: "check_health".to_string(),
            description: "Check the health and availability of documentation providers. Verifies provider endpoints are accessible and measures response times. Use this before querying to identify broken links or API issues.".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "provider": {
                        "type": "string",
                        "description": "Optional: Specific provider to check (e.g., 'Apple', 'Rust', 'MDN'). If omitted, checks all providers.",
                        "enum": [
                            "Apple",
                            "Telegram",
                            "TON",
                            "Cocoon",
                            "Rust",
                            "MDN",
                            "WebFrameworks",
                            "Mlx",
                            "HuggingFace",
                            "QuickNode",
                            "ClaudeAgentSdk",
                            "Vertcoin",
                            "Cuda"
                        ]
                    }
                }
            }),
            input_examples: Some(vec![
                json!({ "provider": "Rust" }),
                json!({}),
            ]),
            allowed_callers: None,
        },
        wrap_handler(|context, value| async move { handle(context, value).await }),
    )
}

async fn handle(context: Arc<AppContext>, value: serde_json::Value) -> Result<ToolResponse> {
    let args: CheckHealthArgs = parse_args(value)?;

    let results = if let Some(provider_name) = args.provider {
        let provider = parse_provider_type(&provider_name)?;
        vec![health::check_provider(&context, provider).await]
    } else {
        health::check_all_providers(&context).await
    };

    // Store health status in AppContext
    {
        let mut health_cache = context.state.provider_health_cache.write().await;
        for result in &results {
            health_cache.insert(result.provider, result.clone());
        }
    }

    let mut lines = vec![
        markdown::header(1, "📊 Provider Health Status"),
        String::new(),
    ];

    let healthy_count = results.iter().filter(|r| r.status == HealthStatus::Healthy).count();
    let degraded_count = results.iter().filter(|r| r.status == HealthStatus::Degraded).count();
    let unavailable_count = results.iter().filter(|r| r.status == HealthStatus::Unavailable).count();

    lines.push(format!(
        "**Summary:** {} healthy, {} degraded, {} unavailable",
        healthy_count, degraded_count, unavailable_count
    ));
    lines.push(String::new());

    for result in &results {
        let status_icon = match result.status {
            HealthStatus::Healthy => "✅",
            HealthStatus::Degraded => "⚠️",
            HealthStatus::Unavailable => "❌",
        };

        let response_time = result
            .response_time_ms
            .map(|ms| format!("{}ms", ms))
            .unwrap_or_else(|| "N/A".to_string());

        let provider_line = format!(
            "{} **{}** — {} ({})",
            status_icon,
            result.provider.name(),
            match result.status {
                HealthStatus::Healthy => "Healthy",
                HealthStatus::Degraded => "Degraded",
                HealthStatus::Unavailable => "Unavailable",
            },
            response_time
        );

        lines.push(provider_line);

        if let Some(error) = &result.error {
            lines.push(format!("  • Error: {}", error));
        }
    }

    lines.push(String::new());
    lines.push(markdown::header(2, "Recommendations"));

    if unavailable_count > 0 {
        lines.push("• Some providers are currently unavailable. They may be experiencing issues or network connectivity problems.".to_string());
    }

    if degraded_count > 0 {
        lines.push("• Some providers have high response times. Consider using alternative providers if performance is critical.".to_string());
    }

    if unavailable_count == 0 && degraded_count == 0 {
        lines.push("• All providers are healthy and responding normally.".to_string());
    }

    let metadata = json!({
        "totalProviders": results.len(),
        "healthy": healthy_count,
        "degraded": degraded_count,
        "unavailable": unavailable_count,
        "results": results,
    });

    Ok(text_response(lines).with_metadata(metadata))
}

fn parse_provider_type(name: &str) -> Result<ProviderType> {
    match name.to_lowercase().as_str() {
        "apple" => Ok(ProviderType::Apple),
        "telegram" => Ok(ProviderType::Telegram),
        "ton" => Ok(ProviderType::TON),
        "cocoon" => Ok(ProviderType::Cocoon),
        "rust" => Ok(ProviderType::Rust),
        "mdn" => Ok(ProviderType::Mdn),
        "webframeworks" | "web frameworks" => Ok(ProviderType::WebFrameworks),
        "mlx" => Ok(ProviderType::Mlx),
        "huggingface" | "hugging face" => Ok(ProviderType::HuggingFace),
        "quicknode" => Ok(ProviderType::QuickNode),
        "claudeagentsdk" | "claude agent sdk" => Ok(ProviderType::ClaudeAgentSdk),
        "vertcoin" => Ok(ProviderType::Vertcoin),
        "cuda" => Ok(ProviderType::Cuda),
        _ => Err(anyhow::anyhow!("Unknown provider: {}", name)),
    }
}
