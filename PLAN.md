# Context-Aware Provider Routing Implementation Plan

## Summary
Integrate the existing `ContextAnalyzer` and `ProviderRouter` modules into the query tool to automatically select the most relevant documentation provider based on file context (language, imports, frameworks) and query content, reducing noise and improving documentation relevance.

## Why This Matters
This feature significantly improves user experience by:
- **Eliminating irrelevant results**: Users won't see React docs when working in Swift files
- **Reducing cognitive load**: No manual provider selection needed
- **Improving accuracy**: Context-aware routing scores providers based on actual file content
- **Faster workflow**: Automatic provider selection means faster documentation access

## Current State

### Existing Infrastructure ✅
The groundwork is already in place:

1. **`crates/docs-mcp-core/src/context_analyzer.rs`** (ALREADY EXISTS)
   - `FileContext` struct with language, imports, frameworks detection
   - `Language` enum supporting Swift, Rust, JS/TS, Python, Solidity, C/C++, CUDA
   - Import extraction methods for all supported languages
   - Lines 63-101: `from_content()` analyzes file path and content

2. **`crates/docs-mcp-core/src/provider_router.rs`** (ALREADY EXISTS)
   - `ProviderRouter` with scoring logic for 13 providers
   - Lines 23-47: `score_providers()` returns all providers ranked by relevance
   - Lines 50-58: `best_provider()` returns top provider if score > 0.3
   - Individual scoring functions for each provider (Apple, Rust, MDN, React, etc.)
   - Lines 560-596: Unit tests validating routing logic

3. **`crates/docs-mcp-core/src/tools/query.rs`**
   - Lines 44-49: Already has optional `file_path` and `file_content` parameters
   - Lines 19-26: Already imports `FileContext` and `ProviderRouter`
   - Needs integration to use the router

4. **`crates/docs-mcp-core/src/lib.rs`**
   - Lines 6-8: Already exports `context_analyzer` and `provider_router` modules

### Current Behavior ❌
The query tool currently:
- Accepts file context parameters but doesn't use them
- Uses hardcoded provider selection logic (needs investigation)
- Doesn't leverage the sophisticated scoring system already built

## Implementation Steps

### Step 1: Integrate Context Analyzer into Query Tool
**File**: `crates/docs-mcp-core/src/tools/query.rs`

1. Locate the query handler function (likely around line 100-300)
2. Before provider detection logic, add:
   ```rust
   // Build file context from provided parameters
   let file_context = if let (Some(path), Some(content)) = (&args.file_path, &args.file_content) {
       FileContext::from_content(Some(path), content)
   } else {
       FileContext::new() // Empty context
   };
   ```

### Step 2: Replace Provider Detection with Router
**File**: `crates/docs-mcp-core/src/tools/query.rs`

1. Find the existing provider detection/selection code (search for `ProviderType::` assignments)
2. Replace with router-based selection:
   ```rust
   // Use context-aware routing to select best provider
   let provider = ProviderRouter::best_provider(&file_context, &args.query)
       .unwrap_or_else(|| {
           // Fallback: use query keyword detection or default provider
           detect_provider_from_query(&args.query)
       });
   ```

3. Keep existing `detect_provider_from_query()` as fallback for when context is unavailable

### Step 3: Add Debug Information for Transparency
**File**: `crates/docs-mcp-core/src/tools/query.rs`

1. After provider selection, add debugging output:
   ```rust
   // Get all provider scores for transparency
   let all_scores = ProviderRouter::score_providers(&file_context, &args.query);

   tracing::debug!(
       target: "docs_mcp_core::query",
       selected_provider = ?provider,
       top_scores = ?all_scores.iter().take(3).collect::<Vec<_>>(),
       "Context-aware provider selection"
   );
   ```

2. Optionally include routing rationale in response metadata:
   ```rust
   // Add to JSON response
   "routing_info": {
       "selected_provider": format!("{:?}", provider),
       "reason": all_scores.first().map(|s| s.reason.clone()),
       "detected_language": format!("{:?}", file_context.language),
       "detected_frameworks": file_context.unique_frameworks()
   }
   ```

### Step 4: Update AppContext to Support Multi-Provider
**File**: `crates/docs-mcp-core/src/state.rs`

Current state likely has single `AppleDocsClient`. Need to:

1. Replace single client with provider manager:
   ```rust
   pub struct AppContext {
       // Replace: client: AppleDocsClient
       // With: provider_manager: Arc<MultiProviderManager>
       providers: Arc<ProviderManager>,
       // ... other fields
   }
   ```

2. Create `ProviderManager` that lazily initializes clients:
   ```rust
   pub struct ProviderManager {
       apple: OnceCell<AppleDocsClient>,
       rust: OnceCell<RustDocsClient>,
       mdn: OnceCell<MdnClient>,
       // ... etc
   }

   impl ProviderManager {
       pub fn get_client(&self, provider: ProviderType) -> Result<&dyn DocsClient> {
           match provider {
               ProviderType::Apple => self.apple.get_or_init(|| AppleDocsClient::new()),
               // ... etc
           }
       }
   }
   ```

### Step 5: Wire Provider Selection Through Query Pipeline
**File**: `crates/docs-mcp-core/src/tools/query.rs`

1. Pass selected provider to documentation fetching logic:
   ```rust
   let client = context.providers.get_client(provider)?;
   let results = client.search(&args.query, args.max_results).await?;
   ```

2. Ensure technology detection still works for provider-specific routing:
   ```rust
   let technology = detect_technology(&args.query, &provider);
   ```

### Step 6: Add Integration Tests
**File**: `crates/docs-mcp-core/src/tools/query.rs` (test module at bottom)

Add tests that verify:
```rust
#[tokio::test]
async fn test_context_aware_routing_swift() {
    let args = json!({
        "query": "show a list",
        "filePath": "View.swift",
        "fileContent": "import SwiftUI\nimport Combine"
    });

    // Assert Apple provider is selected
    // Assert results are from Apple docs
}

#[tokio::test]
async fn test_context_aware_routing_rust() {
    let args = json!({
        "query": "async runtime",
        "filePath": "main.rs",
        "fileContent": "use tokio::runtime::Runtime;"
    });

    // Assert Rust provider is selected
}

#[tokio::test]
async fn test_fallback_without_context() {
    let args = json!({
        "query": "SwiftUI list"
        // No file context provided
    });

    // Assert query-based detection still works
}
```

## Files to Modify

### Primary Changes
1. **`crates/docs-mcp-core/src/tools/query.rs`**
   - Add context building from parameters (20 lines)
   - Replace provider detection with router (30 lines)
   - Add debug logging (15 lines)
   - Add integration tests (100 lines)

2. **`crates/docs-mcp-core/src/state.rs`**
   - Replace single client with ProviderManager (150 lines)
   - Add lazy initialization for all providers (100 lines)

### Supporting Changes
3. **`crates/docs-mcp-core/src/lib.rs`**
   - Update initialization in `run()` function to use ProviderManager
   - Lines 48-56: Replace `AppleDocsClient` with `ProviderManager`

### No Changes Needed ✅
- `context_analyzer.rs` - Already complete
- `provider_router.rs` - Already complete

## Testing Strategy

### Unit Tests
1. **Context Analysis** (already exists in `context_analyzer.rs`)
   - Lines 241-296: Verify import detection for each language

2. **Provider Routing** (already exists in `provider_router.rs`)
   - Lines 565-596: Verify correct provider selection

3. **Integration Tests** (new)
   - Query tool with Swift context → Apple provider
   - Query tool with Rust context → Rust provider
   - Query tool with React context → WebFrameworks provider
   - Query tool with no context → fallback behavior

### Manual Testing
1. **Swift Project**
   ```bash
   # Query with Swift file context
   echo '{"query": "List view", "filePath": "ContentView.swift", "fileContent": "import SwiftUI"}' | \
     your-mcp-tool query
   # Expected: Apple SwiftUI documentation
   ```

2. **Rust Project**
   ```bash
   # Query with Rust file context
   echo '{"query": "async await", "filePath": "main.rs", "fileContent": "use tokio;"}' | \
     your-mcp-tool query
   # Expected: Rust tokio documentation
   ```

3. **No Context**
   ```bash
   # Query without file context
   echo '{"query": "useState hook"}' | your-mcp-tool query
   # Expected: React documentation (via query keywords)
   ```

### Validation Checklist
- [ ] Context analyzer extracts correct language from file extensions
- [ ] Context analyzer extracts imports for all supported languages
- [ ] Provider router scores all providers correctly
- [ ] Best provider selected based on combined score
- [ ] Minimum threshold (0.3) prevents bad matches
- [ ] Fallback logic works when context unavailable
- [ ] Debug logs show routing decisions
- [ ] All existing tests still pass
- [ ] Query results match expected provider

## Risks & Considerations

### 1. **Multi-Provider Client Management**
   - **Risk**: Currently only `AppleDocsClient` exists in state
   - **Impact**: Need to initialize all 13 provider clients
   - **Mitigation**: Use lazy initialization (OnceCell) to avoid startup overhead
   - **Alternative**: Keep single client, add provider routing at network layer

### 2. **Provider API Inconsistencies**
   - **Risk**: Different providers may have different client APIs
   - **Impact**: Need unified interface for all providers
   - **Mitigation**: Check if `multi_provider_client` crate already provides unified API
   - **Action**: Verify provider client compatibility before implementing Step 4

### 3. **Backward Compatibility**
   - **Risk**: Existing queries without context should still work
   - **Impact**: Must maintain query-based detection as fallback
   - **Mitigation**: Keep existing detection logic, only add context routing
   - **Test**: Verify all existing query patterns still work

### 4. **Context Overhead**
   - **Risk**: Sending file content on every query adds latency
   - **Impact**: Performance degradation for large files
   - **Mitigation**:
     - Optional parameters (already implemented)
     - Truncate file content to first 500 lines
     - Cache context by file path
   - **Future**: Add context caching layer

### 5. **False Positives**
   - **Risk**: Router might select wrong provider for ambiguous queries
   - **Impact**: Irrelevant documentation results
   - **Mitigation**:
     - Tune scoring thresholds (currently 0.3)
     - Add explicit provider override parameter
     - Log routing decisions for debugging
   - **Monitor**: Collect telemetry on routing accuracy

### 6. **Provider Coverage Gaps**
   - **Risk**: Some languages/frameworks not covered by any provider
   - **Impact**: Router returns None, query fails
   - **Mitigation**: Add generic "web search" fallback provider
   - **Future**: Expand provider coverage based on usage patterns

### 7. **Testing Complexity**
   - **Risk**: Need to test 13 providers × multiple languages
   - **Impact**: Large test matrix
   - **Mitigation**: Focus on top 5 providers initially
   - **Action**: Prioritize Apple, Rust, MDN, WebFrameworks, HuggingFace

## Success Criteria

1. ✅ Context analyzer correctly detects language and imports
2. ✅ Provider router selects most relevant provider (score > 0.3)
3. ✅ Query results match expected provider for given context
4. ✅ Fallback works when no context provided
5. ✅ All existing tests pass
6. ✅ New integration tests validate end-to-end routing
7. ✅ Debug logs provide visibility into routing decisions
8. ✅ No performance regression (< 50ms overhead)

## Future Enhancements

1. **Context Caching**: Cache file context by path to avoid re-parsing
2. **Multi-Provider Results**: Show results from top 2-3 providers
3. **Learning**: Track which providers users find most helpful
4. **Provider Override**: Add explicit `provider` parameter for user control
5. **Confidence Scores**: Show routing confidence in response metadata
6. **Workspace Analysis**: Analyze entire project dependencies for better context
