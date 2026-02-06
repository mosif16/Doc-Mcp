//! Provider metrics tracking for documentation retrieval performance

use std::{
    collections::HashMap,
    sync::Arc,
    time::Duration,
};

use multi_provider_client::types::ProviderType;
use serde::Serialize;
use time::OffsetDateTime;
use tokio::sync::RwLock;

/// Metrics collector for tracking provider performance
#[derive(Clone, Default)]
pub struct MetricsCollector {
    inner: Arc<RwLock<MetricsData>>,
}

#[derive(Default)]
struct MetricsData {
    provider_metrics: HashMap<ProviderType, ProviderMetrics>,
}

/// Performance metrics for a specific provider
#[derive(Debug, Clone, Serialize, Default)]
pub struct ProviderMetrics {
    /// Total number of requests
    pub total_requests: u64,
    /// Number of successful requests
    pub successful_requests: u64,
    /// Number of failed requests
    pub failed_requests: u64,
    /// Average latency in milliseconds
    pub avg_latency_ms: f64,
    /// Minimum latency in milliseconds
    pub min_latency_ms: u64,
    /// Maximum latency in milliseconds
    pub max_latency_ms: u64,
    /// Last request timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_request: Option<OffsetDateTime>,
    /// Recent latencies (last 100 requests)
    #[serde(skip)]
    recent_latencies: Vec<u64>,
}

impl ProviderMetrics {
    fn record_request(&mut self, latency: Duration, success: bool) {
        self.total_requests += 1;

        if success {
            self.successful_requests += 1;
        } else {
            self.failed_requests += 1;
        }

        let latency_ms = latency.as_millis() as u64;

        // Update min/max
        if self.min_latency_ms == 0 || latency_ms < self.min_latency_ms {
            self.min_latency_ms = latency_ms;
        }
        if latency_ms > self.max_latency_ms {
            self.max_latency_ms = latency_ms;
        }

        // Track recent latencies for rolling average
        self.recent_latencies.push(latency_ms);
        if self.recent_latencies.len() > 100 {
            self.recent_latencies.remove(0);
        }

        // Calculate average from recent latencies
        if !self.recent_latencies.is_empty() {
            let sum: u64 = self.recent_latencies.iter().sum();
            self.avg_latency_ms = sum as f64 / self.recent_latencies.len() as f64;
        }

        self.last_request = Some(OffsetDateTime::now_utc());
    }

    /// Get success rate as a percentage
    pub fn success_rate(&self) -> f64 {
        if self.total_requests == 0 {
            return 0.0;
        }
        (self.successful_requests as f64 / self.total_requests as f64) * 100.0
    }
}

impl MetricsCollector {
    /// Create a new metrics collector
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a provider request
    pub async fn record_request(
        &self,
        provider: ProviderType,
        latency: Duration,
        success: bool,
    ) {
        let mut data = self.inner.write().await;
        let metrics = data
            .provider_metrics
            .entry(provider)
            .or_insert_with(ProviderMetrics::default);
        metrics.record_request(latency, success);
    }

    /// Get metrics for a specific provider
    pub async fn get_provider_metrics(&self, provider: ProviderType) -> Option<ProviderMetrics> {
        let data = self.inner.read().await;
        data.provider_metrics.get(&provider).cloned()
    }

    /// Get all provider metrics
    pub async fn get_all_metrics(&self) -> HashMap<ProviderType, ProviderMetrics> {
        let data = self.inner.read().await;
        data.provider_metrics.clone()
    }

    /// Reset all metrics
    pub async fn reset(&self) {
        let mut data = self.inner.write().await;
        data.provider_metrics.clear();
    }
}

/// Dashboard representation of metrics
#[derive(Debug, Clone, Serialize)]
pub struct MetricsDashboard {
    /// Metrics by provider
    pub providers: HashMap<String, ProviderMetricsSummary>,
    /// Overall statistics
    pub overall: OverallMetrics,
    /// Timestamp when dashboard was generated
    #[serde(with = "time::serde::rfc3339")]
    pub generated_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProviderMetricsSummary {
    pub name: String,
    pub total_requests: u64,
    pub successful_requests: u64,
    pub failed_requests: u64,
    pub success_rate: f64,
    pub avg_latency_ms: f64,
    pub min_latency_ms: u64,
    pub max_latency_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_request: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OverallMetrics {
    pub total_requests: u64,
    pub total_providers: usize,
    pub active_providers: usize,
    pub avg_success_rate: f64,
}

impl MetricsDashboard {
    /// Create a dashboard from collected metrics
    pub fn from_metrics(metrics: HashMap<ProviderType, ProviderMetrics>) -> Self {
        let mut providers = HashMap::new();
        let mut total_requests = 0;
        let mut total_success_rate = 0.0;
        let mut active_providers = 0;

        for (provider, provider_metrics) in &metrics {
            if provider_metrics.total_requests > 0 {
                active_providers += 1;
            }

            total_requests += provider_metrics.total_requests;
            total_success_rate += provider_metrics.success_rate();

            providers.insert(
                provider.name().to_string(),
                ProviderMetricsSummary {
                    name: provider.name().to_string(),
                    total_requests: provider_metrics.total_requests,
                    successful_requests: provider_metrics.successful_requests,
                    failed_requests: provider_metrics.failed_requests,
                    success_rate: provider_metrics.success_rate(),
                    avg_latency_ms: provider_metrics.avg_latency_ms,
                    min_latency_ms: provider_metrics.min_latency_ms,
                    max_latency_ms: provider_metrics.max_latency_ms,
                    last_request: provider_metrics.last_request,
                },
            );
        }

        let avg_success_rate = if !metrics.is_empty() {
            total_success_rate / metrics.len() as f64
        } else {
            0.0
        };

        Self {
            providers,
            overall: OverallMetrics {
                total_requests,
                total_providers: metrics.len(),
                active_providers,
                avg_success_rate,
            },
            generated_at: OffsetDateTime::now_utc(),
        }
    }
}
