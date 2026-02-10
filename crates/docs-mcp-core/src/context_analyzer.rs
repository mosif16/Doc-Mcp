//! Context analyzer for extracting file and project context
//!
//! This module analyzes the current file context (imports, syntax patterns)
//! to help determine which documentation provider is most relevant.

use std::collections::HashSet;

/// File context extracted from the current editing environment
#[derive(Debug, Clone, Default)]
pub struct FileContext {
    /// Programming language detected from file extension or content
    pub language: Option<Language>,
    /// Import statements or dependencies found in the file
    pub imports: Vec<String>,
    /// Package/framework names detected
    pub frameworks: Vec<String>,
    /// File extension
    pub file_extension: Option<String>,
}

/// Supported programming languages
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Swift,
    Rust,
    JavaScript,
    TypeScript,
    Python,
    Solidity,
    C,
    Cpp,
    ObjectiveC,
    Other,
}

impl Language {
    /// Detect language from file extension
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "swift" => Some(Language::Swift),
            "rs" => Some(Language::Rust),
            "js" | "mjs" | "cjs" => Some(Language::JavaScript),
            "ts" | "tsx" | "mts" | "cts" => Some(Language::TypeScript),
            "jsx" => Some(Language::JavaScript),
            "py" | "pyw" => Some(Language::Python),
            "sol" => Some(Language::Solidity),
            "c" | "h" => Some(Language::C),
            "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => Some(Language::Cpp),
            "m" | "mm" => Some(Language::ObjectiveC),
            "cu" | "cuh" => Some(Language::Cpp), // CUDA uses C++
            _ => None,
        }
    }
}

impl FileContext {
    /// Create a new empty file context
    pub fn new() -> Self {
        Self::default()
    }

    /// Analyze file content to extract context
    pub fn from_content(file_path: Option<&str>, content: &str) -> Self {
        let mut context = Self::new();

        // Extract file extension and detect language
        if let Some(path) = file_path {
            context.file_extension = path.rsplit('.').next().map(String::from);
            if let Some(ext) = &context.file_extension {
                context.language = Language::from_extension(ext);
            }
        }

        // Extract imports and frameworks based on language
        match context.language {
            Some(Language::Swift) => {
                context.extract_swift_imports(content);
            }
            Some(Language::Rust) => {
                context.extract_rust_imports(content);
            }
            Some(Language::JavaScript | Language::TypeScript) => {
                context.extract_js_imports(content);
            }
            Some(Language::Python) => {
                context.extract_python_imports(content);
            }
            Some(Language::Solidity) => {
                context.extract_solidity_imports(content);
            }
            Some(Language::Cpp) => {
                // Check for CUDA-specific patterns
                if content.contains("__global__") || content.contains("cudaMalloc") {
                    context.frameworks.push("cuda".to_string());
                }
            }
            _ => {}
        }

        context
    }

    /// Extract Swift import statements
    fn extract_swift_imports(&mut self, content: &str) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("import ") {
                if let Some(module) = trimmed.strip_prefix("import ").and_then(|s| s.split_whitespace().next()) {
                    self.imports.push(module.to_string());
                    self.frameworks.push(module.to_lowercase());
                }
            }
        }
    }

    /// Extract Rust use statements and crate dependencies
    fn extract_rust_imports(&mut self, content: &str) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("use ") {
                if let Some(module) = trimmed.strip_prefix("use ").and_then(|s| s.split("::").next()) {
                    self.imports.push(module.to_string());
                    // Extract crate name
                    if !module.starts_with("crate") && !module.starts_with("super") && !module.starts_with("self") {
                        self.frameworks.push(module.to_string());
                    }
                }
            } else if trimmed.starts_with("extern crate ") {
                if let Some(crate_name) = trimmed.strip_prefix("extern crate ").and_then(|s| s.split_whitespace().next()) {
                    let crate_name = crate_name.trim_end_matches(';');
                    self.frameworks.push(crate_name.to_string());
                }
            }
        }
    }

    /// Extract JavaScript/TypeScript import statements
    fn extract_js_imports(&mut self, content: &str) {
        for line in content.lines() {
            let trimmed = line.trim();

            // ES6 imports: import ... from 'package'
            if trimmed.starts_with("import ") {
                if let Some(from_part) = trimmed.split(" from ").nth(1) {
                    if let Some(package) = self.extract_quoted_string(from_part) {
                        self.imports.push(package.clone());
                        if !package.starts_with('.') && !package.starts_with('/') {
                            self.frameworks.push(self.extract_package_name(&package));
                        }
                    }
                }
            }

            // CommonJS require: const/var/let x = require('package')
            if trimmed.contains("require(") {
                if let Some(start) = trimmed.find("require(") {
                    let after = &trimmed[start + 8..];
                    if let Some(package) = self.extract_quoted_string(after) {
                        self.imports.push(package.clone());
                        if !package.starts_with('.') && !package.starts_with('/') {
                            self.frameworks.push(self.extract_package_name(&package));
                        }
                    }
                }
            }
        }
    }

    /// Extract Python import statements
    fn extract_python_imports(&mut self, content: &str) {
        for line in content.lines() {
            let trimmed = line.trim();

            // import module
            if trimmed.starts_with("import ") {
                if let Some(module) = trimmed.strip_prefix("import ").and_then(|s| s.split_whitespace().next()) {
                    let module = module.trim_end_matches(',');
                    self.imports.push(module.to_string());
                    self.frameworks.push(module.split('.').next().unwrap_or(module).to_string());
                }
            }

            // from module import ...
            if trimmed.starts_with("from ") {
                if let Some(module) = trimmed.strip_prefix("from ").and_then(|s| s.split_whitespace().next()) {
                    self.imports.push(module.to_string());
                    self.frameworks.push(module.split('.').next().unwrap_or(module).to_string());
                }
            }
        }
    }

    /// Extract Solidity import statements
    fn extract_solidity_imports(&mut self, content: &str) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("import ") {
                if let Some(import_path) = self.extract_quoted_string(trimmed) {
                    self.imports.push(import_path);
                }
            }
        }
    }

    /// Extract string from quotes (single or double)
    fn extract_quoted_string(&self, text: &str) -> Option<String> {
        // Try double quotes
        if let Some(start) = text.find('"') {
            if let Some(end) = text[start + 1..].find('"') {
                return Some(text[start + 1..start + 1 + end].to_string());
            }
        }

        // Try single quotes
        if let Some(start) = text.find('\'') {
            if let Some(end) = text[start + 1..].find('\'') {
                return Some(text[start + 1..start + 1 + end].to_string());
            }
        }

        None
    }

    /// Extract base package name from scoped packages like @scope/package or package/subpath
    fn extract_package_name(&self, package: &str) -> String {
        // Handle scoped packages like @react/core
        if package.starts_with('@') {
            package.split('/').take(2).collect::<Vec<_>>().join("/")
        } else {
            // Handle regular packages, take only the base name
            package.split('/').next().unwrap_or(package).to_string()
        }
    }

    /// Get unique frameworks detected
    pub fn unique_frameworks(&self) -> HashSet<String> {
        self.frameworks.iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swift_imports() {
        let content = r#"
import SwiftUI
import Foundation
import Combine
        "#;
        let ctx = FileContext::from_content(Some("test.swift"), content);
        assert_eq!(ctx.language, Some(Language::Swift));
        assert!(ctx.frameworks.contains(&"swiftui".to_string()));
        assert!(ctx.frameworks.contains(&"foundation".to_string()));
    }

    #[test]
    fn test_rust_imports() {
        let content = r#"
use tokio::runtime::Runtime;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
        "#;
        let ctx = FileContext::from_content(Some("test.rs"), content);
        assert_eq!(ctx.language, Some(Language::Rust));
        assert!(ctx.frameworks.contains(&"tokio".to_string()));
        assert!(ctx.frameworks.contains(&"serde".to_string()));
    }

    #[test]
    fn test_js_imports() {
        let content = r#"
import React from 'react';
import { useState } from 'react';
const axios = require('axios');
        "#;
        let ctx = FileContext::from_content(Some("test.js"), content);
        assert_eq!(ctx.language, Some(Language::JavaScript));
        assert!(ctx.frameworks.contains(&"react".to_string()));
        assert!(ctx.frameworks.contains(&"axios".to_string()));
    }

    #[test]
    fn test_python_imports() {
        let content = r#"
import transformers
from mlx import nn
import torch.nn as nn
        "#;
        let ctx = FileContext::from_content(Some("test.py"), content);
        assert_eq!(ctx.language, Some(Language::Python));
        assert!(ctx.frameworks.contains(&"transformers".to_string()));
        assert!(ctx.frameworks.contains(&"mlx".to_string()));
    }
}
