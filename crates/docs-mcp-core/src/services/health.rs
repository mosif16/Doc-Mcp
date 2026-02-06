use anyhow::Result;
use multi_provider_client::types::ProviderType;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

use crate::state::AppContext;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderHealth {
    pub provider: ProviderType,
    pub status: HealthStatus,
    pub response_time_ms: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unavailable,
}

impl ProviderHealth {
    fn healthy(provider: ProviderType, response_time_ms: u64) -> Self {
        Self {
            provider,
            status: HealthStatus::Healthy,
            response_time_ms: Some(response_time_ms),
            error: None,
        }
    }

    fn degraded(provider: ProviderType, response_time_ms: u64) -> Self {
        Self {
            provider,
            status: HealthStatus::Degraded,
            response_time_ms: Some(response_time_ms),
            error: Some("High response time".to_string()),
        }
    }

    fn unavailable(provider: ProviderType, error: String) -> Self {
        Self {
            provider,
            status: HealthStatus::Unavailable,
            response_time_ms: None,
            error: Some(error),
        }
    }
}

/// Check health of all documentation providers
pub async fn check_all_providers(context: &AppContext) -> Vec<ProviderHealth> {
    let providers = [
        ProviderType::Apple,
        ProviderType::Telegram,
        ProviderType::TON,
        ProviderType::Cocoon,
        ProviderType::Rust,
        ProviderType::Mdn,
        ProviderType::WebFrameworks,
        ProviderType::Mlx,
        ProviderType::HuggingFace,
        ProviderType::QuickNode,
        ProviderType::ClaudeAgentSdk,
        ProviderType::Vertcoin,
        ProviderType::Cuda,
    ];

    let mut results = Vec::with_capacity(providers.len());
    for provider in providers {
        results.push(check_provider(context, provider).await);
    }

    results
}

/// Check health of a specific provider
pub async fn check_provider(context: &AppContext, provider: ProviderType) -> ProviderHealth {
    let start = Instant::now();

    let result = tokio::time::timeout(
        Duration::from_secs(10),
        check_provider_endpoint(context, provider),
    )
    .await;

    match result {
        Ok(Ok(())) => {
            let elapsed = start.elapsed().as_millis() as u64;
            // Consider response times over 5 seconds as degraded
            if elapsed > 5000 {
                ProviderHealth::degraded(provider, elapsed)
            } else {
                ProviderHealth::healthy(provider, elapsed)
            }
        }
        Ok(Err(e)) => ProviderHealth::unavailable(provider, e.to_string()),
        Err(_) => ProviderHealth::unavailable(provider, "Request timed out after 10 seconds".to_string()),
    }
}

/// Check a provider's endpoint by attempting to fetch its technologies list
async fn check_provider_endpoint(context: &AppContext, provider: ProviderType) -> Result<()> {
    // Attempt to fetch technologies for the provider
    // This is a lightweight operation that validates the provider is accessible
    context.providers.get_technologies_for(provider).await?;
    Ok(())
}
