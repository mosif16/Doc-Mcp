//! Helper utilities for tracking metrics during provider operations

use std::{sync::Arc, time::Instant};

use multi_provider_client::types::ProviderType;

use crate::state::AppContext;

/// Wraps an async operation and records its metrics
pub async fn with_metrics<F, Fut, T>(
    context: &Arc<AppContext>,
    provider: ProviderType,
    operation: F,
) -> anyhow::Result<T>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    let start = Instant::now();
    let result = operation().await;
    let latency = start.elapsed();
    let success = result.is_ok();

    // Record metrics
    context.metrics.record_request(provider, latency, success).await;

    result
}
