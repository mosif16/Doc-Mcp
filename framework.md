# Framework and Package Best Practices Guide

This document provides comprehensive best practices for the frameworks, libraries, and patterns used in the Doc-Mcp codebase. It serves as a reference for maintaining code quality and consistency.

## Table of Contents

1. [Rust Edition & Toolchain](#rust-edition--toolchain)
2. [Async Runtime (Tokio)](#async-runtime-tokio)
3. [HTTP Client (Reqwest)](#http-client-reqwest)
4. [Serialization (Serde)](#serialization-serde)
5. [Error Handling (Anyhow & Thiserror)](#error-handling-anyhow--thiserror)
6. [Concurrency Patterns](#concurrency-patterns)
7. [Caching Strategies](#caching-strategies)
8. [Observability (Tracing)](#observability-tracing)
9. [HTML Parsing (Scraper)](#html-parsing-scraper)
10. [MCP Protocol Implementation](#mcp-protocol-implementation)
11. [Testing Practices](#testing-practices)
12. [Code Organization](#code-organization)

---

## Rust Edition & Toolchain

### Version Requirements

```toml
[workspace.package]
edition = "2021"
rust-version = "1.76"
```

**Best Practices:**
- Use Rust 2021 edition for all crates
- Minimum supported Rust version (MSRV): 1.76
- Use resolver = "2" in workspace for improved dependency resolution

### Linting Configuration

```toml
[workspace.lints.clippy]
pedantic = "warn"
unwrap_used = "warn"
expect_used = "warn"
```

**Guidelines:**
- Prefer `.context()` or `.ok()` over `.unwrap()` and `.expect()` in library code
- Use `.expect()` only during initialization where panic is acceptable
- Address all pedantic clippy warnings or explicitly allow with documented reason

---

## Async Runtime (Tokio)

### Configuration

```toml
tokio = { version = "1.48", features = ["macros", "rt-multi-thread", "fs", "io-util", "io-std"] }
```

### Initialization Pattern

```rust
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing first
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Application logic
    Ok(())
}
```

### Best Practices

**1. Use `spawn_blocking` for CPU-intensive work:**
```rust
// GOOD: Prevents blocking the async runtime
let parsed: Value = tokio::task::spawn_blocking(move || {
    serde_json::from_slice(&bytes)
}).await??;

// BAD: Blocks the async runtime
let parsed: Value = serde_json::from_slice(&bytes)?;
```

**2. Parallel execution with `tokio::join!`:**
```rust
// Execute multiple futures concurrently
let (apple, telegram, rust) = tokio::join!(
    self.apple.get_technologies(),
    self.telegram.get_technologies(),
    self.rust.get_technologies(),
);
```

**3. Use `tokio::fs` for file operations:**
```rust
// GOOD: Non-blocking I/O
let contents = tokio::fs::read_to_string(&path).await?;

// BAD: Blocks the async runtime
let contents = std::fs::read_to_string(&path)?;
```

**4. Timeouts on async operations:**
```rust
use tokio::time::{timeout, Duration};

let result = timeout(Duration::from_secs(30), async_operation())
    .await
    .context("Operation timed out")?;
```

---

## HTTP Client (Reqwest)

### Configuration

```toml
reqwest = { version = "0.12", features = ["json", "gzip", "brotli", "rustls-tls"] }
```

### Client Initialization Pattern

```rust
use reqwest::Client;
use std::time::Duration;

fn create_http_client() -> Client {
    Client::builder()
        .user_agent("MultiDocsMCP/1.0")
        .timeout(Duration::from_secs(30))
        .gzip(true)
        .brotli(true)
        .build()
        .expect("failed to build reqwest client")
}
```

### Best Practices

**1. Reuse client instances:**
```rust
// GOOD: Create once, reuse everywhere
pub struct MyClient {
    http: Client,  // Shared across all requests
}

// BAD: Creating new client per request
async fn fetch(&self) {
    let client = Client::new();  // Expensive!
}
```

**2. Check response status before parsing:**
```rust
async fn fetch_json<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
    let response = self.http.get(url).send().await?;

    if !response.status().is_success() {
        anyhow::bail!("HTTP {} for {}", response.status(), url);
    }

    let data = response.json::<T>().await
        .context("Failed to parse JSON response")?;

    Ok(data)
}
```

**3. Handle rate limiting gracefully:**
```rust
if response.status() == StatusCode::TOO_MANY_REQUESTS {
    let retry_after = response
        .headers()
        .get("Retry-After")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(60);

    tokio::time::sleep(Duration::from_secs(retry_after)).await;
    // Retry request
}
```

**4. Standard timeout values:**
| Operation Type | Timeout |
|----------------|---------|
| API fetch | 30 seconds |
| Spec download | 60 seconds |
| Health check | 5 seconds |

---

## Serialization (Serde)

### Configuration

```toml
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_yaml = "0.9"  # For YAML parsing
```

### Best Practices

**1. Use derive macros with appropriate attributes:**
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse {
    pub item_count: usize,

    #[serde(default)]
    pub items: Vec<Item>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page: Option<String>,
}
```

**2. Handle optional fields gracefully:**
```rust
#[derive(Deserialize)]
pub struct Config {
    // Use default if missing
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,

    // Skip if None when serializing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

fn default_timeout() -> u64 { 30 }
```

**3. Use enums for type discrimination:**
```rust
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SymbolContent {
    Apple(AppleSymbolData),
    Rust(RustSymbolData),
    Telegram(TelegramMethodData),
}
```

**4. Handle legacy format compatibility:**
```rust
// Try new format first, fall back to legacy
fn deserialize_with_fallback<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    // Try wrapped format
    if let Ok(entry) = serde_json::from_slice::<CacheEntry<T>>(bytes) {
        return Ok(entry.value);
    }
    // Fall back to bare value
    serde_json::from_slice(bytes).context("Failed to deserialize")
}
```

---

## Error Handling (Anyhow & Thiserror)

### Configuration

```toml
anyhow = "1.0"     # Application-level errors
thiserror = "1.0"  # Library-level errors
```

### Best Practices

**1. Use `anyhow::Result` for application code:**
```rust
use anyhow::{Context, Result};

pub async fn fetch_documentation(&self, id: &str) -> Result<Documentation> {
    let url = format!("{}/docs/{}", BASE_URL, id);

    let response = self.http.get(&url)
        .send()
        .await
        .context("Failed to connect to documentation server")?;

    let data = response.json()
        .await
        .with_context(|| format!("Failed to parse documentation for {}", id))?;

    Ok(data)
}
```

**2. Use `thiserror` for library-level errors:**
```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CacheError {
    #[error("Cache entry not found: {key}")]
    NotFound { key: String },

    #[error("Cache entry expired: {key} (age: {age_secs}s)")]
    Expired { key: String, age_secs: u64 },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

**3. Provide actionable error context:**
```rust
// GOOD: Tells user what to do
.context("No technology selected. Call discover_technologies then choose_technology first.")

// BAD: Just states the problem
.context("No technology")
```

**4. Graceful degradation for non-critical failures:**
```rust
// Log and continue instead of propagating
let items = match self.provider.search(query).await {
    Ok(items) => items,
    Err(e) => {
        tracing::warn!(error = %e, "Search failed, returning empty results");
        Vec::new()
    }
};
```

---

## Concurrency Patterns

### Smart Pointer Usage

**`Arc<T>` for shared ownership:**
```rust
pub struct AppContext {
    pub client: Arc<AppleDocsClient>,
    pub providers: Arc<ProviderClients>,
    pub state: Arc<ServerState>,
}
```

**`RwLock` for read-heavy data:**
```rust
// Use RwLock when reads >> writes
pub struct ServerState {
    // Multiple readers OR single writer
    active_technology: RwLock<Option<String>>,
    framework_cache: RwLock<HashMap<String, FrameworkData>>,
}
```

**`Mutex` for append-only collections:**
```rust
// Use Mutex for sequential writes
pub struct ServerState {
    // Only writes, no concurrent reads needed
    telemetry_log: Mutex<Vec<TelemetryEntry>>,
}
```

### Best Practices

**1. Minimize lock scope:**
```rust
// GOOD: Short lock duration
let tech = {
    let guard = self.active_technology.read().await;
    guard.clone()
};
// Lock released, continue with cloned value

// BAD: Holding lock during I/O
let guard = self.active_technology.read().await;
let result = expensive_operation(&*guard).await;  // Lock held!
```

**2. Use `DashMap` for concurrent collections:**
```rust
use dashmap::DashMap;

pub struct MemoryCache<T> {
    entries: DashMap<String, CacheEntry<T>>,  // Lock-free access
}

impl<T: Clone> MemoryCache<T> {
    pub fn get(&self, key: &str) -> Option<T> {
        self.entries.get(key).map(|e| e.value.clone())
    }
}
```

**3. Prevent thundering herd with double-check locking:**
```rust
pub async fn get_or_fetch(&self, key: &str) -> Result<Value> {
    // Fast path: check cache without lock
    if let Some(value) = self.cache.get(key) {
        return Ok(value);
    }

    // Acquire lock for fetch
    let _lock = self.fetch_lock.lock().await;

    // Double-check after lock (another task may have fetched)
    if let Some(value) = self.cache.get(key) {
        return Ok(value);
    }

    // Fetch and cache
    let value = self.fetch_remote(key).await?;
    self.cache.insert(key, value.clone());
    Ok(value)
}
```

**4. Use atomic operations for statistics:**
```rust
use std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};

pub struct CacheStats {
    hits: AtomicUsize,
    misses: AtomicUsize,
    bytes_served: AtomicU64,
}

impl CacheStats {
    pub fn record_hit(&self, bytes: usize) {
        self.hits.fetch_add(1, Ordering::Relaxed);
        self.bytes_served.fetch_add(bytes as u64, Ordering::Relaxed);
    }
}
```

---

## Caching Strategies

### Two-Tier Architecture

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│  Memory Cache   │ --> │   Disk Cache    │ --> │  Remote Server  │
│  (DashMap)      │     │  (JSON files)   │     │  (HTTP)         │
│  TTL: minutes   │     │  TTL: hours     │     │                 │
└─────────────────┘     └─────────────────┘     └─────────────────┘
```

### Memory Cache Implementation

```rust
use dashmap::DashMap;
use time::{Duration, OffsetDateTime};

pub struct MemoryCache<T> {
    entries: DashMap<String, CacheEntry<T>>,
    ttl: Duration,
    stats: CacheStats,
}

struct CacheEntry<T> {
    value: T,
    expires_at: OffsetDateTime,
}

impl<T: Clone> MemoryCache<T> {
    pub fn new(ttl: Duration) -> Self {
        Self {
            entries: DashMap::new(),
            ttl,
            stats: CacheStats::default(),
        }
    }

    pub fn get(&self, key: &str) -> Option<T> {
        let entry = self.entries.get(key)?;

        if OffsetDateTime::now_utc() > entry.expires_at {
            drop(entry);
            self.entries.remove(key);
            self.stats.record_miss();
            return None;
        }

        self.stats.record_hit(std::mem::size_of::<T>());
        Some(entry.value.clone())
    }

    pub fn insert(&self, key: String, value: T) {
        let entry = CacheEntry {
            value,
            expires_at: OffsetDateTime::now_utc() + self.ttl,
        };
        self.entries.insert(key, entry);
    }
}
```

### Disk Cache Implementation

```rust
use tokio::fs;
use std::path::PathBuf;

pub struct DiskCache {
    dir: PathBuf,
    max_size_bytes: u64,
}

impl DiskCache {
    pub async fn load<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let path = self.path_for_key(key);

        match fs::read(&path).await {
            Ok(bytes) => {
                // Deserialize in blocking task to avoid reactor blocking
                let value = tokio::task::spawn_blocking(move || {
                    serde_json::from_slice(&bytes)
                }).await??;
                Ok(Some(value))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub async fn store<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let path = self.path_for_key(key);
        let value = value.clone();

        // Serialize in blocking task
        let bytes = tokio::task::spawn_blocking(move || {
            serde_json::to_vec(&value)
        }).await??;

        // Atomic write: temp file + rename
        let temp_path = path.with_extension("tmp");
        fs::write(&temp_path, &bytes).await?;
        fs::rename(&temp_path, &path).await?;

        Ok(())
    }
}
```

### TTL Guidelines

| Data Type | Memory TTL | Disk TTL |
|-----------|------------|----------|
| API specs (stable) | 1 hour | 24 hours |
| Search indexes | 24 hours | 7 days |
| Documentation content | 30 minutes | 24 hours |
| User preferences | N/A | Persistent |

---

## Observability (Tracing)

### Configuration

```toml
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["fmt", "env-filter"] }
```

### Initialization

```rust
use tracing_subscriber::{fmt, EnvFilter};

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(true)
        .init();
}
```

### Best Practices

**1. Use `#[instrument]` for async functions:**
```rust
#[instrument(name = "provider_client.get_technologies", skip(self))]
pub async fn get_technologies(&self) -> Result<Vec<Technology>> {
    // Function body
}
```

**2. Add structured fields to spans:**
```rust
#[instrument(
    name = "cache.load",
    skip(self),
    fields(cache_key = %key, cache_hit = tracing::field::Empty)
)]
pub async fn load(&self, key: &str) -> Result<Option<Value>> {
    let span = tracing::Span::current();

    if let Some(value) = self.memory_cache.get(key) {
        span.record("cache_hit", true);
        return Ok(Some(value));
    }

    span.record("cache_hit", false);
    // ... disk lookup
}
```

**3. Use appropriate log levels:**
```rust
// ERROR: Unrecoverable failures
tracing::error!(error = %e, "Failed to initialize server");

// WARN: Recoverable issues, degraded functionality
tracing::warn!(error = %e, "Cache write failed, continuing without cache");

// INFO: Important state changes
tracing::info!(provider = %name, "Provider initialized");

// DEBUG: Detailed operational info
tracing::debug!(key = %cache_key, "Cache hit");

// TRACE: Very detailed debugging
tracing::trace!(bytes = %data.len(), "Received response body");
```

**4. Record telemetry for tool execution:**
```rust
pub struct TelemetryEntry {
    pub timestamp: OffsetDateTime,
    pub tool_name: String,
    pub latency_ms: u64,
    pub success: bool,
    pub error: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

impl AppContext {
    pub fn record_telemetry(&self, entry: TelemetryEntry) {
        let mut log = self.state.telemetry_log.lock().unwrap();
        if log.len() >= 200 {
            log.drain(0..50);  // Keep last 150 entries
        }
        log.push(entry);
    }
}
```

---

## HTML Parsing (Scraper)

### Configuration

```toml
scraper = "0.21"
```

### Best Practices

**1. Compile selectors once:**
```rust
use once_cell::sync::Lazy;
use scraper::Selector;

static CODE_BLOCK_SELECTOR: Lazy<Selector> = Lazy::new(|| {
    Selector::parse("pre > code").expect("Invalid selector")
});

static HEADING_SELECTOR: Lazy<Selector> = Lazy::new(|| {
    Selector::parse("h1, h2, h3").expect("Invalid selector")
});
```

**2. Extract text content safely:**
```rust
use scraper::Html;

fn extract_text(html: &str, selector: &Selector) -> Vec<String> {
    let document = Html::parse_document(html);

    document
        .select(selector)
        .map(|el| el.text().collect::<String>().trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}
```

**3. Handle missing elements gracefully:**
```rust
fn extract_title(html: &Html) -> Option<String> {
    html.select(&TITLE_SELECTOR)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .filter(|s| !s.is_empty())
}
```

**4. Extract code examples with language info:**
```rust
fn extract_code_examples(html: &Html) -> Vec<CodeExample> {
    html.select(&CODE_BLOCK_SELECTOR)
        .filter_map(|el| {
            let code = el.text().collect::<String>();
            let language = el
                .value()
                .attr("class")
                .and_then(|c| c.split_whitespace().find(|s| s.starts_with("language-")))
                .map(|s| s.strip_prefix("language-").unwrap_or(""))
                .unwrap_or("text")
                .to_string();

            if code.trim().is_empty() {
                return None;
            }

            Some(CodeExample { code, language })
        })
        .collect()
}
```

---

## MCP Protocol Implementation

### Dual Framing Support

```rust
#[derive(Debug, Clone, Copy)]
enum TransportFraming {
    JsonLines,       // Simple: one JSON per line
    ContentLength,   // LSP-style: Content-Length header + body
}

fn detect_framing(first_line: &str) -> TransportFraming {
    if first_line.starts_with('{') || first_line.starts_with('[') {
        TransportFraming::JsonLines
    } else if first_line.starts_with("Content-Length:") {
        TransportFraming::ContentLength
    } else {
        TransportFraming::JsonLines  // Default
    }
}
```

### Request/Response Types

```rust
#[derive(Debug, Deserialize)]
struct RpcRequest {
    #[serde(default)]
    id: Option<serde_json::Value>,
    method: String,
    #[serde(default)]
    params: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct RpcResponse {
    jsonrpc: &'static str,  // Always "2.0"
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RpcError>,
}

#[derive(Debug, Serialize)]
struct RpcError {
    code: i32,
    message: String,
}
```

### Method Routing

```rust
async fn handle_request(ctx: Arc<AppContext>, request: RpcRequest) -> Option<RpcResponse> {
    // Notifications have no ID and expect no response
    if request.id.is_none() {
        handle_notification(&request.method, request.params);
        return None;
    }

    let result = match request.method.as_str() {
        "initialize" => handle_initialize(request.params),
        "tools/list" => handle_tools_list(&ctx).await,
        "tools/call" => handle_tools_call(&ctx, request.params).await,
        _ => Err(RpcError { code: -32601, message: "Method not found".into() }),
    };

    Some(match result {
        Ok(value) => RpcResponse::success(request.id, value),
        Err(error) => RpcResponse::error(request.id, error),
    })
}
```

### Tool Handler Pattern

```rust
pub type ToolHandler = Arc<
    dyn Fn(Arc<AppContext>, serde_json::Value) -> BoxFuture<'static, Result<ToolResponse>>
        + Send
        + Sync
>;

pub fn wrap_handler<F, Fut>(handler: F) -> ToolHandler
where
    F: Fn(Arc<AppContext>, serde_json::Value) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<ToolResponse>> + Send + 'static,
{
    Arc::new(move |context, value| {
        let fut = handler(context, value);
        Box::pin(fut)
    })
}
```

---

## Testing Practices

### Configuration

```toml
[dev-dependencies]
tokio = { workspace = true, features = ["test-util"] }
tempfile = { workspace = true }
insta = { workspace = true }
```

### Unit Testing Async Code

```rust
#[tokio::test]
async fn test_cache_hit() {
    let cache = MemoryCache::new(Duration::minutes(10));
    cache.insert("key".into(), "value".into());

    let result = cache.get("key");
    assert_eq!(result, Some("value".into()));
}

#[tokio::test]
async fn test_cache_expiry() {
    let cache = MemoryCache::new(Duration::seconds(1));
    cache.insert("key".into(), "value".into());

    tokio::time::sleep(Duration::from_secs(2)).await;

    let result = cache.get("key");
    assert_eq!(result, None);
}
```

### Testing with Temporary Files

```rust
use tempfile::TempDir;

#[tokio::test]
async fn test_disk_cache() {
    let temp_dir = TempDir::new().unwrap();
    let cache = DiskCache::new(temp_dir.path());

    cache.store("key", &"value".to_string()).await.unwrap();

    let loaded: Option<String> = cache.load("key").await.unwrap();
    assert_eq!(loaded, Some("value".to_string()));
}
```

### Snapshot Testing

```rust
use insta::assert_json_snapshot;

#[test]
fn test_tool_definition() {
    let tool = create_query_tool();
    assert_json_snapshot!(tool.definition);
}
```

### Integration Testing MCP Protocol

```bash
# Test MCP handshake and tools/list
printf '{"jsonrpc":"2.0","method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}},"id":1}\n{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}\n{"jsonrpc":"2.0","method":"tools/list","params":{},"id":2}\n' | ./target/release/docs-mcp-cli
```

---

## Code Organization

### Workspace Structure

```
project-root/
├── Cargo.toml           # Workspace configuration
├── apps/
│   └── cli/             # Binary entry points
│       └── src/
│           └── main.rs
├── crates/
│   ├── core/            # Core business logic
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── state.rs
│   │       ├── tools/
│   │       └── services/
│   ├── client/          # HTTP clients
│   │   └── src/
│   │       ├── lib.rs
│   │       └── cache/
│   └── providers/       # Provider implementations
│       └── src/
│           ├── lib.rs
│           ├── types.rs
│           └── [provider]/
```

### Module Organization

```rust
// lib.rs - Public API surface
pub mod types;
pub mod client;

pub use types::{Technology, SymbolData};
pub use client::MyClient;

// client.rs - Implementation
mod cache;
mod http;

pub struct MyClient { ... }

impl MyClient {
    pub async fn search(&self, query: &str) -> Result<Vec<Item>> { ... }
    pub async fn get_item(&self, id: &str) -> Result<Item> { ... }
}
```

### Adding a New Provider

1. **Create module structure:**
   ```
   src/provider_name/
   ├── mod.rs      # Exports
   ├── types.rs    # Data structures
   └── client.rs   # HTTP client
   ```

2. **Implement standard interface:**
   ```rust
   impl ProviderClient {
       pub fn new() -> Self { ... }
       pub async fn get_technologies(&self) -> Result<Vec<Technology>> { ... }
       pub async fn search(&self, query: &str) -> Result<Vec<Item>> { ... }
       pub async fn get_item(&self, id: &str) -> Result<ItemDetails> { ... }
   }
   ```

3. **Add to aggregator:**
   ```rust
   // In ProviderClients struct
   pub new_provider: NewProviderClient,

   // In ProviderClients::new()
   new_provider: NewProviderClient::new(),
   ```

4. **Add unified type conversions:**
   ```rust
   impl UnifiedTechnology {
       pub fn from_new_provider(tech: NewProviderTechnology) -> Self { ... }
   }
   ```

---

## Summary Checklist

### Before Committing

- [ ] Run `cargo clippy --all-targets` and address warnings
- [ ] Run `cargo test` and ensure all tests pass
- [ ] Run `cargo fmt` for consistent formatting
- [ ] Add `#[instrument]` to new async functions
- [ ] Use `.context()` for all error propagation
- [ ] Use `Arc` for shared state, `RwLock` for read-heavy, `Mutex` for write-heavy
- [ ] Add cache invalidation strategy for new data types
- [ ] Document public APIs with doc comments

### Performance Checklist

- [ ] Use `spawn_blocking` for CPU-intensive work
- [ ] Reuse HTTP clients
- [ ] Implement two-tier caching for remote data
- [ ] Use atomic operations for statistics
- [ ] Minimize lock scope
- [ ] Use `DashMap` for concurrent collections

### Security Checklist

- [ ] Use `rustls-tls` instead of OpenSSL
- [ ] Validate all user inputs
- [ ] Sanitize file paths (no path traversal)
- [ ] Set reasonable timeouts on all I/O
- [ ] Use atomic writes for cache persistence
