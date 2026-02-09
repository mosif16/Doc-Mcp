use docs_mcp::export::{ExportData, ExportMetadata, ProviderExportData};
use multi_provider_client::types::ProviderType;

#[test]
fn test_export_data_serialization() {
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
    assert!(json.contains("1.0.0"));
    assert!(json.contains("metadata"));
}

#[test]
fn test_export_data_deserialization() {
    let json = r#"{
        "metadata": {
            "timestamp": "2026-02-09T00:00:00Z",
            "format_version": "1.0.0",
            "cli_version": "0.1.0"
        },
        "active_provider": "Apple",
        "active_technology": null,
        "framework_index": null,
        "recent_queries": [],
        "telemetry": []
    }"#;

    let export_data: ExportData = serde_json::from_str(json).unwrap();
    assert_eq!(export_data.metadata.format_version, "1.0.0");
    assert_eq!(export_data.active_provider, ProviderType::Apple);
    assert!(export_data.active_technology.is_none());
}

#[test]
fn test_provider_export_data_serialization() {
    let export_data = ProviderExportData {
        provider: ProviderType::Rust,
        technologies: vec![],
        metadata: ExportMetadata {
            timestamp: "2026-02-09T00:00:00Z".to_string(),
            format_version: "1.0.0".to_string(),
            cli_version: "0.1.0".to_string(),
        },
    };

    let json = serde_json::to_string_pretty(&export_data).unwrap();
    assert!(json.contains("Rust"));
    assert!(json.contains("technologies"));
    assert!(json.contains("metadata"));
}

#[tokio::test]
async fn test_export_state() {
    let result = docs_mcp::export_state().await;
    assert!(result.is_ok());

    let json = result.unwrap();
    assert!(json.contains("metadata"));
    assert!(json.contains("format_version"));
    assert!(json.contains("active_provider"));
}

#[tokio::test]
async fn test_export_provider_apple() {
    let result = docs_mcp::export_provider("apple").await;
    assert!(result.is_ok());

    let json = result.unwrap();
    assert!(json.contains("Apple"));
    assert!(json.contains("technologies"));
}

#[tokio::test]
async fn test_export_provider_rust() {
    let result = docs_mcp::export_provider("rust").await;
    assert!(result.is_ok());

    let json = result.unwrap();
    assert!(json.contains("Rust"));
    assert!(json.contains("technologies"));
}

#[tokio::test]
async fn test_export_provider_invalid() {
    let result = docs_mcp::export_provider("invalid_provider").await;
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Unknown provider"));
}
