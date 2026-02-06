//! Metrics dashboard tool for visualizing provider performance

use std::sync::Arc;

use anyhow::Result;
use serde::Deserialize;
use serde_json::json;

use crate::{
    metrics::MetricsDashboard,
    state::{AppContext, ToolDefinition, ToolHandler, ToolResponse},
    tools::{parse_args, text_response, wrap_handler},
};

#[derive(Debug, Deserialize)]
struct Args {
    #[serde(default)]
    format: OutputFormat,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum OutputFormat {
    #[default]
    Json,
    Text,
}

pub fn definition() -> (ToolDefinition, ToolHandler) {
    let definition = ToolDefinition {
        name: "metrics_dashboard".to_string(),
        description: "Get real-time metrics dashboard showing documentation retrieval performance across all providers. Shows request counts, success rates, latency statistics, and helps identify bottlenecks.".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "format": {
                    "type": "string",
                    "enum": ["json", "text"],
                    "description": "Output format for the metrics (default: json)",
                    "default": "json"
                }
            }
        }),
        input_examples: Some(vec![
            json!({
                "format": "json"
            }),
            json!({
                "format": "text"
            }),
        ]),
        allowed_callers: None,
    };

    (definition, wrap_handler(handler))
}

async fn handler(context: Arc<AppContext>, args: serde_json::Value) -> Result<ToolResponse> {
    let args: Args = parse_args(args)?;

    // Collect all metrics
    let all_metrics = context.metrics.get_all_metrics().await;
    let dashboard = MetricsDashboard::from_metrics(all_metrics);

    match args.format {
        OutputFormat::Json => {
            // Return JSON format
            let json_output = serde_json::to_string_pretty(&dashboard)?;
            Ok(text_response(vec![json_output]))
        }
        OutputFormat::Text => {
            // Return human-readable text format
            let mut lines = vec![];

            lines.push("# Provider Metrics Dashboard".to_string());
            lines.push("".to_string());
            lines.push(format!(
                "Generated at: {}",
                dashboard.generated_at.format(&time::format_description::well_known::Rfc3339)?
            ));
            lines.push("".to_string());

            // Overall statistics
            lines.push("## Overall Statistics".to_string());
            lines.push(format!(
                "- Total Requests: {}",
                dashboard.overall.total_requests
            ));
            lines.push(format!(
                "- Total Providers: {}",
                dashboard.overall.total_providers
            ));
            lines.push(format!(
                "- Active Providers: {}",
                dashboard.overall.active_providers
            ));
            lines.push(format!(
                "- Average Success Rate: {:.2}%",
                dashboard.overall.avg_success_rate
            ));
            lines.push("".to_string());

            // Provider breakdown
            lines.push("## Provider Performance".to_string());
            lines.push("".to_string());

            let mut providers: Vec<_> = dashboard.providers.values().collect();
            providers.sort_by(|a, b| b.total_requests.cmp(&a.total_requests));

            for provider in providers {
                lines.push(format!("### {}", provider.name));
                lines.push(format!("- Total Requests: {}", provider.total_requests));
                lines.push(format!(
                    "- Successful: {} | Failed: {}",
                    provider.successful_requests, provider.failed_requests
                ));
                lines.push(format!("- Success Rate: {:.2}%", provider.success_rate));

                if provider.total_requests > 0 {
                    lines.push(format!(
                        "- Latency: avg={:.2}ms, min={}ms, max={}ms",
                        provider.avg_latency_ms, provider.min_latency_ms, provider.max_latency_ms
                    ));
                }

                if let Some(last_request) = provider.last_request {
                    lines.push(format!(
                        "- Last Request: {}",
                        last_request.format(&time::format_description::well_known::Rfc3339)?
                    ));
                }

                lines.push("".to_string());
            }

            // Performance insights
            lines.push("## Performance Insights".to_string());
            lines.push("".to_string());

            if !dashboard.providers.is_empty() {
                // Find fastest and slowest providers
                let mut active_providers: Vec<_> = dashboard
                    .providers
                    .values()
                    .filter(|p| p.total_requests > 0)
                    .collect();

                if !active_providers.is_empty() {
                    active_providers.sort_by(|a, b| {
                        a.avg_latency_ms
                            .partial_cmp(&b.avg_latency_ms)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });

                    if let Some(fastest) = active_providers.first() {
                        lines.push(format!(
                            "**Fastest Provider:** {} ({:.2}ms avg latency)",
                            fastest.name, fastest.avg_latency_ms
                        ));
                    }

                    if let Some(slowest) = active_providers.last() {
                        lines.push(format!(
                            "**Slowest Provider:** {} ({:.2}ms avg latency)",
                            slowest.name, slowest.avg_latency_ms
                        ));
                    }

                    // Find most reliable
                    active_providers.sort_by(|a, b| {
                        b.success_rate
                            .partial_cmp(&a.success_rate)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });

                    if let Some(most_reliable) = active_providers.first() {
                        lines.push(format!(
                            "**Most Reliable:** {} ({:.2}% success rate)",
                            most_reliable.name, most_reliable.success_rate
                        ));
                    }
                }
            } else {
                lines.push("No metrics data available yet. Make some queries to see performance data.".to_string());
            }

            Ok(text_response(lines))
        }
    }
}
