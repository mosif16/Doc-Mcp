use std::{collections::HashMap, sync::Arc, time::Duration};

use multi_provider_client::types::ProviderType;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use tokio::sync::RwLock;

/// Health status for a provider
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum HealthStatus {
    /// Provider is healthy and responding
    Healthy,
    /// Provider is experiencing degraded performance
    Degraded,
    /// Provider is unavailable or failing
    Unhealthy,
    /// Health status is not yet known
    Unknown,
}

/// Health check result for a provider
#[derive(Debug, Clone, Serialize)]
pub struct ProviderHealth {
    pub provider: ProviderType,
    pub status: HealthStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub last_check: OffsetDateTime,
    pub response_time_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Manager for provider health monitoring
#[derive(Clone)]
pub struct HealthMonitor {
    health_state: Arc<RwLock<HashMap<ProviderType, ProviderHealth>>>,
}

impl Default for HealthMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl HealthMonitor {
    /// Create a new health monitor
    #[must_use]
    pub fn new() -> Self {
        Self {
            health_state: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get the health status for a specific provider
    pub async fn get_provider_health(&self, provider: ProviderType) -> Option<ProviderHealth> {
        self.health_state.read().await.get(&provider).cloned()
    }

    /// Get health status for all providers
    pub async fn get_all_health(&self) -> HashMap<ProviderType, ProviderHealth> {
        self.health_state.read().await.clone()
    }

    /// Update health status for a provider
    pub async fn update_health(&self, health: ProviderHealth) {
        self.health_state
            .write()
            .await
            .insert(health.provider, health);
    }

    /// Check health of a specific provider
    pub async fn check_provider(&self, provider: ProviderType) -> ProviderHealth {
        let start = std::time::Instant::now();
        let result = self.perform_health_check(provider).await;
        let elapsed = start.elapsed().as_millis() as u64;

        let health = match result {
            Ok(()) => ProviderHealth {
                provider,
                status: if elapsed < 1000 {
                    HealthStatus::Healthy
                } else if elapsed < 3000 {
                    HealthStatus::Degraded
                } else {
                    HealthStatus::Unhealthy
                },
                last_check: OffsetDateTime::now_utc(),
                response_time_ms: Some(elapsed),
                error: None,
            },
            Err(e) => ProviderHealth {
                provider,
                status: HealthStatus::Unhealthy,
                last_check: OffsetDateTime::now_utc(),
                response_time_ms: Some(elapsed),
                error: Some(e.to_string()),
            },
        };

        self.update_health(health.clone()).await;
        health
    }

    /// Check health of all providers
    pub async fn check_all_providers(&self) -> HashMap<ProviderType, ProviderHealth> {
        let providers = vec![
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

        let mut results = HashMap::new();
        for provider in providers {
            let health = self.check_provider(provider).await;
            results.insert(provider, health);
        }

        results
    }

    /// Perform actual health check for a provider
    async fn perform_health_check(&self, provider: ProviderType) -> anyhow::Result<()> {
        // Simple check: attempt to get technologies from the provider
        // This validates that the provider can respond to basic requests
        let clients = multi_provider_client::ProviderClients::new();

        match provider {
            ProviderType::Apple => {
                clients.apple.get_technologies().await?;
            }
            ProviderType::Telegram => {
                clients.telegram.get_technologies().await?;
            }
            ProviderType::TON => {
                clients.ton.get_technologies().await?;
            }
            ProviderType::Cocoon => {
                clients.cocoon.get_technologies().await?;
            }
            ProviderType::Rust => {
                clients.rust.get_technologies().await?;
            }
            ProviderType::Mdn => {
                clients.mdn.get_technologies().await?;
            }
            ProviderType::WebFrameworks => {
                clients.web_frameworks.get_technologies().await?;
            }
            ProviderType::Mlx => {
                clients.mlx.get_technologies().await?;
            }
            ProviderType::HuggingFace => {
                clients.huggingface.get_technologies().await?;
            }
            ProviderType::QuickNode => {
                clients.quicknode.get_technologies().await?;
            }
            ProviderType::ClaudeAgentSdk => {
                clients.claude_agent_sdk.get_technologies().await?;
            }
            ProviderType::Vertcoin => {
                clients.vertcoin.get_technologies().await?;
            }
            ProviderType::Cuda => {
                clients.cuda.get_technologies().await?;
            }
        }

        Ok(())
    }

    /// Start periodic health checks in the background
    pub fn start_periodic_checks(self, interval: Duration) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut interval_timer = tokio::time::interval(interval);
            loop {
                interval_timer.tick().await;
                tracing::debug!(target: "docs_mcp_core::health", "Running periodic health checks");

                let results = self.check_all_providers().await;

                for (provider, health) in results {
                    match health.status {
                        HealthStatus::Unhealthy => {
                            tracing::warn!(
                                target: "docs_mcp_core::health",
                                provider = %provider.name(),
                                error = ?health.error,
                                "Provider is unhealthy"
                            );
                        }
                        HealthStatus::Degraded => {
                            tracing::info!(
                                target: "docs_mcp_core::health",
                                provider = %provider.name(),
                                response_time_ms = health.response_time_ms,
                                "Provider is experiencing degraded performance"
                            );
                        }
                        _ => {}
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_monitor_creation() {
        let monitor = HealthMonitor::new();
        let health = monitor.get_all_health().await;
        assert!(health.is_empty());
    }

    #[tokio::test]
    async fn test_update_health() {
        let monitor = HealthMonitor::new();
        let health = ProviderHealth {
            provider: ProviderType::Apple,
            status: HealthStatus::Healthy,
            last_check: OffsetDateTime::now_utc(),
            response_time_ms: Some(100),
            error: None,
        };

        monitor.update_health(health.clone()).await;
        let retrieved = monitor.get_provider_health(ProviderType::Apple).await;
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().status, HealthStatus::Healthy);
    }
}
