use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use time;

use docs_mcp_core::state::{AppContext, FrameworkIndexEntry, SearchQueryLog, TelemetryEntry};
use multi_provider_client::types::{ProviderType, UnifiedTechnology};

/// Export format for documentation index
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportData {
    /// Metadata about the export
    pub metadata: ExportMetadata,
    /// Active provider at time of export
    pub active_provider: ProviderType,
    /// Active technology (if any)
    pub active_technology: Option<UnifiedTechnology>,
    /// Framework index entries
    pub framework_index: Option<Vec<ExportIndexEntry>>,
    /// Recent search queries
    pub recent_queries: Vec<SearchQueryLog>,
    /// Telemetry data
    pub telemetry: Vec<TelemetryEntry>,
}

/// Metadata about the export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportMetadata {
    /// Timestamp of the export
    pub timestamp: String,
    /// Version of the export format
    pub format_version: String,
    /// CLI version
    pub cli_version: String,
}

/// Simplified index entry for export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportIndexEntry {
    pub id: String,
    pub tokens: Vec<String>,
    pub title: String,
    pub kind: Option<String>,
    pub url: Option<String>,
}

impl From<&FrameworkIndexEntry> for ExportIndexEntry {
    fn from(entry: &FrameworkIndexEntry) -> Self {
        Self {
            id: entry.id.clone(),
            tokens: entry.tokens.clone(),
            title: entry.reference.title.clone().unwrap_or_default(),
            kind: entry.reference.kind.clone(),
            url: entry.reference.url.clone(),
        }
    }
}

/// Export the current documentation state to JSON
pub async fn export_to_json(context: Arc<AppContext>) -> Result<String> {
    let active_provider = *context.state.active_provider.read().await;
    let active_technology = context.state.active_unified_technology.read().await.clone();
    let framework_index = context.state.framework_index.read().await.clone();
    let recent_queries = context.state.recent_queries.lock().await.clone();
    let telemetry = context.state.telemetry_log.lock().await.clone();

    let export_data = ExportData {
        metadata: ExportMetadata {
            timestamp: time::OffsetDateTime::now_utc()
                .format(&time::format_description::well_known::Rfc3339)
                .unwrap_or_else(|_| "unknown".to_string()),
            format_version: "1.0.0".to_string(),
            cli_version: env!("CARGO_PKG_VERSION").to_string(),
        },
        active_provider,
        active_technology,
        framework_index: framework_index
            .map(|entries| entries.iter().map(ExportIndexEntry::from).collect()),
        recent_queries,
        telemetry,
    };

    serde_json::to_string_pretty(&export_data).map_err(Into::into)
}

/// Export provider-specific data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderExportData {
    pub provider: ProviderType,
    pub technologies: Vec<UnifiedTechnology>,
    pub metadata: ExportMetadata,
}

/// Export data for a specific provider
pub async fn export_provider_data(
    context: Arc<AppContext>,
    provider: ProviderType,
) -> Result<String> {
    // Fetch available technologies for the provider
    let technologies = context
        .providers
        .discover_technologies(Some(provider), None)
        .await?;

    let export_data = ProviderExportData {
        provider,
        technologies,
        metadata: ExportMetadata {
            timestamp: time::OffsetDateTime::now_utc()
                .format(&time::format_description::well_known::Rfc3339)
                .unwrap_or_else(|_| "unknown".to_string()),
            format_version: "1.0.0".to_string(),
            cli_version: env!("CARGO_PKG_VERSION").to_string(),
        },
    };

    serde_json::to_string_pretty(&export_data).map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use docs_mcp_client::AppleDocsClient;

    #[tokio::test]
    async fn test_export_to_json() {
        let client = AppleDocsClient::new();
        let context = Arc::new(AppContext::new(client));

        let result = export_to_json(context).await;
        assert!(result.is_ok());

        let json = result.unwrap();
        assert!(json.contains("metadata"));
        assert!(json.contains("format_version"));
    }

    #[tokio::test]
    async fn test_export_data_serialization() {
        let export_data = ExportData {
            metadata: ExportMetadata {
                timestamp: "2026-02-09T00:00:00Z".to_string(),
                format_version: "1.0.0".to_string(),
                cli_version: "0.1.0".to_string(),
            },
            active_provider: ProviderType::Apple,
            active_technology: None,
            framework_index: None,
            recent_queries: vec![],
            telemetry: vec![],
        };

        let json = serde_json::to_string_pretty(&export_data).unwrap();
        assert!(json.contains("Apple"));
        assert!(json.contains("format_version"));
    }
}
