//! Provider routing logic for context-aware documentation selection
//!
//! This module scores and ranks documentation providers based on the current
//! file context to provide the most relevant documentation.

use multi_provider_client::types::ProviderType;

use crate::context_analyzer::{FileContext, Language};

/// Score for a provider-query match (0.0 = no match, 1.0 = perfect match)
#[derive(Debug, Clone, PartialEq)]
pub struct ProviderScore {
    pub provider: ProviderType,
    pub score: f32,
    pub reason: String,
}

/// Routes queries to the most appropriate provider based on context
pub struct ProviderRouter;

impl ProviderRouter {
    /// Score all providers for the given context and query
    pub fn score_providers(
        context: &FileContext,
        query: &str,
    ) -> Vec<ProviderScore> {
        let mut scores = Vec::new();

        scores.push(Self::score_apple(context, query));
        scores.push(Self::score_rust(context, query));
        scores.push(Self::score_telegram(context, query));
        scores.push(Self::score_ton(context, query));
        scores.push(Self::score_cocoon(context, query));
        scores.push(Self::score_mdn(context, query));
        scores.push(Self::score_web_frameworks(context, query));
        scores.push(Self::score_mlx(context, query));
        scores.push(Self::score_huggingface(context, query));
        scores.push(Self::score_quicknode(context, query));
        scores.push(Self::score_claude_agent_sdk(context, query));
        scores.push(Self::score_vertcoin(context, query));
        scores.push(Self::score_cuda(context, query));

        // Sort by score descending
        scores.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

        scores
    }

    /// Get the best matching provider
    pub fn best_provider(
        context: &FileContext,
        query: &str,
    ) -> Option<ProviderType> {
        let scores = Self::score_providers(context, query);
        scores.first()
            .filter(|s| s.score > 0.3) // Minimum threshold
            .map(|s| s.provider)
    }

    /// Score Apple documentation provider
    fn score_apple(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Language match
        if matches!(context.language, Some(Language::Swift | Language::ObjectiveC)) {
            score += 0.4;
            reasons.push("Swift/ObjC file");
        }

        // Framework match - Apple frameworks
        let apple_frameworks = [
            "swiftui", "uikit", "foundation", "combine", "coredata", "cloudkit",
            "mapkit", "avfoundation", "webkit", "coreml", "createml", "vision",
            "naturallanguage", "arkit", "realitykit", "metal", "spritekit", "scenekit",
            "healthkit", "storekit", "gamekit", "passkit", "photokit", "widgetkit",
            "activitykit", "appintents", "charts", "observation", "swiftdata",
        ];

        for framework in &context.frameworks {
            if apple_frameworks.contains(&framework.to_lowercase().as_str()) {
                score += 0.3;
                reasons.push("Apple framework import");
                break;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("swift") || query_lower.contains("ios") || query_lower.contains("macos")
            || query_lower.contains("xcode") || query_lower.contains("apple")
        {
            score += 0.3;
            reasons.push("Apple keyword in query");
        }

        // Check for specific Apple framework names in query
        for framework in &apple_frameworks {
            if query_lower.contains(framework) {
                score += 0.4;
                reasons.push("Framework name in query");
                break;
            }
        }

        ProviderScore {
            provider: ProviderType::Apple,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score Rust documentation provider
    fn score_rust(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Language match
        if context.language == Some(Language::Rust) {
            score += 0.5;
            reasons.push("Rust file");
        }

        // Crate match
        let rust_crates = [
            "tokio", "serde", "reqwest", "axum", "actix", "diesel", "sqlx",
            "rocket", "clap", "tracing", "anyhow", "thiserror", "async-std",
            "hyper", "warp", "tonic", "prost", "futures", "rayon",
        ];

        for framework in &context.frameworks {
            if rust_crates.contains(&framework.as_str()) || framework == "std" || framework == "core" {
                score += 0.3;
                reasons.push("Rust crate import");
                break;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("rust") || query_lower.contains("cargo") || query_lower.contains("::") {
            score += 0.3;
            reasons.push("Rust keyword in query");
        }

        ProviderScore {
            provider: ProviderType::Rust,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score Telegram Bot API provider
    fn score_telegram(context: &FileContext, _query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check for telegram-related imports
        for framework in &context.frameworks {
            let fw_lower = framework.to_lowercase();
            if fw_lower.contains("telegram") || fw_lower.contains("telethon") || fw_lower.contains("python-telegram-bot") {
                score += 0.5;
                reasons.push("Telegram library import");
                break;
            }
        }

        // Query keywords checked in query parameter
        let query_lower = _query.to_lowercase();
        if query_lower.contains("telegram") || query_lower.contains("bot") && query_lower.contains("send")
            || query_lower.contains("getme") || query_lower.contains("getupdates")
        {
            score += 0.5;
            reasons.push("Telegram keyword in query");
        }

        ProviderScore {
            provider: ProviderType::Telegram,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score TON blockchain provider
    fn score_ton(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check for TON-related imports
        for framework in &context.frameworks {
            let fw_lower = framework.to_lowercase();
            if fw_lower.contains("ton") || fw_lower == "tact" || fw_lower == "func" {
                score += 0.5;
                reasons.push("TON library import");
                break;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("ton") || query_lower.contains("tact") || query_lower.contains("func")
            || query_lower.contains("jetton") || query_lower.contains("tvm")
        {
            score += 0.5;
            reasons.push("TON keyword in query");
        }

        // Solidity might indicate blockchain interest
        if context.language == Some(Language::Solidity) {
            score += 0.1;
            reasons.push("Smart contract language");
        }

        ProviderScore {
            provider: ProviderType::TON,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score Cocoon confidential computing provider
    fn score_cocoon(_context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        let query_lower = query.to_lowercase();
        if query_lower.contains("cocoon") || query_lower.contains("confidential computing")
            || query_lower.contains("tdx")
        {
            score = 0.7;
            reasons.push("Cocoon keyword in query");
        }

        ProviderScore {
            provider: ProviderType::Cocoon,
            score,
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score MDN Web Docs provider
    fn score_mdn(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Language match
        if matches!(context.language, Some(Language::JavaScript | Language::TypeScript)) {
            score += 0.3;
            reasons.push("JavaScript/TypeScript file");
        }

        // Query keywords for web APIs
        let query_lower = query.to_lowercase();
        let web_keywords = [
            "dom", "fetch", "promise", "array", "object", "map", "set",
            "localstorage", "indexeddb", "websocket", "canvas", "webgl",
            "geolocation", "notification", "mdn", "javascript", "typescript",
        ];

        for keyword in &web_keywords {
            if query_lower.contains(keyword) {
                score += 0.4;
                reasons.push("Web API keyword in query");
                break;
            }
        }

        // Avoid false positives when React/Next/Node are clearly indicated
        if query_lower.contains("react") || query_lower.contains("next") || query_lower.contains("node") {
            score *= 0.5;
        }

        ProviderScore {
            provider: ProviderType::Mdn,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score Web Frameworks provider (React, Next.js, Node.js, Bun)
    fn score_web_frameworks(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Language match
        if matches!(context.language, Some(Language::JavaScript | Language::TypeScript)) {
            score += 0.2;
            reasons.push("JS/TS file");
        }

        // Framework imports
        let web_frameworks = ["react", "next", "express", "vue", "angular", "svelte"];
        for framework in &context.frameworks {
            let fw_lower = framework.to_lowercase();
            if web_frameworks.contains(&fw_lower.as_str()) || fw_lower.contains("react") || fw_lower.contains("next") {
                score += 0.5;
                reasons.push("Web framework import");
                break;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("react") || query_lower.contains("next") || query_lower.contains("node")
            || query_lower.contains("bun") || query_lower.contains("hook") && (query_lower.contains("use") || query_lower.contains("effect"))
        {
            score += 0.5;
            reasons.push("Framework keyword in query");
        }

        ProviderScore {
            provider: ProviderType::WebFrameworks,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score MLX (Apple Silicon ML) provider
    fn score_mlx(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check for MLX imports
        for framework in &context.frameworks {
            let fw_lower = framework.to_lowercase();
            if fw_lower.contains("mlx") || fw_lower == "mlx" {
                score += 0.6;
                reasons.push("MLX import");
                break;
            }
        }

        // Language context - MLX supports Swift and Python
        if matches!(context.language, Some(Language::Swift | Language::Python)) {
            if query.to_lowercase().contains("mlx") || query.to_lowercase().contains("apple silicon") {
                score += 0.3;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("mlx") || query_lower.contains("apple silicon ml")
            || query_lower.contains("mlxarray") || query_lower.contains("unified memory")
        {
            score += 0.4;
            reasons.push("MLX keyword in query");
        }

        ProviderScore {
            provider: ProviderType::Mlx,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score Hugging Face provider
    fn score_huggingface(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check for HF imports
        for framework in &context.frameworks {
            let fw_lower = framework.to_lowercase();
            if fw_lower.contains("transformers") || fw_lower.contains("huggingface") {
                score += 0.6;
                reasons.push("Transformers/HF import");
                break;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("huggingface") || query_lower.contains("transformers")
            || query_lower.contains("llama") || query_lower.contains("mistral")
            || query_lower.contains("from_pretrained") || query_lower.contains("pipeline")
        {
            score += 0.5;
            reasons.push("HF keyword in query");
        }

        ProviderScore {
            provider: ProviderType::HuggingFace,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score QuickNode/Solana provider
    fn score_quicknode(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check for Solana-related imports
        for framework in &context.frameworks {
            let fw_lower = framework.to_lowercase();
            if fw_lower.contains("solana") || fw_lower.contains("quicknode") || fw_lower.contains("@solana") {
                score += 0.6;
                reasons.push("Solana library import");
                break;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("solana") || query_lower.contains("quicknode")
            || query_lower.contains("getaccountinfo") || query_lower.contains("lamports")
        {
            score += 0.5;
            reasons.push("Solana keyword in query");
        }

        ProviderScore {
            provider: ProviderType::QuickNode,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score Claude Agent SDK provider
    fn score_claude_agent_sdk(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check for SDK imports
        for framework in &context.frameworks {
            let fw_lower = framework.to_lowercase();
            if fw_lower.contains("claude") && (fw_lower.contains("agent") || fw_lower.contains("sdk")) {
                score += 0.7;
                reasons.push("Claude Agent SDK import");
                break;
            }
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("claude agent sdk") || query_lower.contains("claude-agent-sdk")
            || query_lower.contains("claudeclient") || query_lower.contains("claudesdkclient")
        {
            score += 0.6;
            reasons.push("Claude SDK keyword in query");
        }

        ProviderScore {
            provider: ProviderType::ClaudeAgentSdk,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score Vertcoin blockchain provider
    fn score_vertcoin(_context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        let query_lower = query.to_lowercase();
        if query_lower.contains("vertcoin") || query_lower.contains("vtc")
            || query_lower.contains("verthash")
        {
            score = 0.7;
            reasons.push("Vertcoin keyword in query");
        }

        ProviderScore {
            provider: ProviderType::Vertcoin,
            score,
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }

    /// Score CUDA GPU programming provider
    fn score_cuda(context: &FileContext, query: &str) -> ProviderScore {
        let mut score = 0.0;
        let mut reasons = Vec::new();

        // Check language and file extension
        if matches!(context.language, Some(Language::Cpp | Language::C)) {
            if let Some(ext) = &context.file_extension {
                if ext == "cu" || ext == "cuh" {
                    score += 0.6;
                    reasons.push("CUDA file");
                }
            }
        }

        // Check for CUDA frameworks (already detected in context analyzer)
        if context.frameworks.iter().any(|f| f == "cuda") {
            score += 0.5;
            reasons.push("CUDA import/usage");
        }

        // Query keywords
        let query_lower = query.to_lowercase();
        if query_lower.contains("cuda") || query_lower.contains("__global__")
            || query_lower.contains("cudamalloc") || query_lower.contains("nvidia")
        {
            score += 0.5;
            reasons.push("CUDA keyword in query");
        }

        ProviderScore {
            provider: ProviderType::Cuda,
            score: score.min(1.0),
            reason: if reasons.is_empty() {
                "No match".to_string()
            } else {
                reasons.join(", ")
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context_analyzer::FileContext;

    #[test]
    fn test_swift_routing() {
        let content = "import SwiftUI\nimport Combine";
        let context = FileContext::from_content(Some("View.swift"), content);
        let best = ProviderRouter::best_provider(&context, "show a list");
        assert_eq!(best, Some(ProviderType::Apple));
    }

    #[test]
    fn test_rust_routing() {
        let content = "use tokio::runtime::Runtime;";
        let context = FileContext::from_content(Some("main.rs"), content);
        let best = ProviderRouter::best_provider(&context, "async runtime");
        assert_eq!(best, Some(ProviderType::Rust));
    }

    #[test]
    fn test_react_routing() {
        let content = "import React from 'react';\nimport { useState } from 'react';";
        let context = FileContext::from_content(Some("Component.tsx"), content);
        let best = ProviderRouter::best_provider(&context, "useState hook");
        assert_eq!(best, Some(ProviderType::WebFrameworks));
    }

    #[test]
    fn test_mlx_routing() {
        let content = "import mlx\nimport mlx.nn as nn";
        let context = FileContext::from_content(Some("model.py"), content);
        let best = ProviderRouter::best_provider(&context, "neural network");
        assert_eq!(best, Some(ProviderType::Mlx));
    }
}
