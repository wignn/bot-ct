#![allow(dead_code)]
use serde::{Deserialize, Serialize};

// ─── Request Types ───────────────────────────────────────────

/// Top-level request body for Gemini `generateContent`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiRequest {
    pub contents: Vec<Content>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<Content>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation_config: Option<GenerationConfig>,
}

/// A single content block containing a role and parts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    pub role: String,
    pub parts: Vec<Part>,
}

/// A part of a content block. Currently supports text only.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub text: String,
}

/// Generation parameters sent with the request.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<u32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
}

// ─── Response Types ──────────────────────────────────────────

/// Top-level response from Gemini `generateContent`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiResponse {
    pub candidates: Option<Vec<Candidate>>,

    #[serde(default)]
    pub prompt_feedback: Option<PromptFeedback>,
}

/// A candidate response from the model.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub content: Option<Content>,
    pub finish_reason: Option<String>,
}

/// Feedback about the prompt (e.g., safety blocking).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptFeedback {
    pub block_reason: Option<String>,
}

// ─── Error Response ──────────────────────────────────────────

/// Error response body from the Gemini API.
#[derive(Debug, Deserialize)]
pub struct GeminiApiError {
    pub error: GeminiApiErrorDetail,
}

/// Detailed error information.
#[derive(Debug, Deserialize)]
pub struct GeminiApiErrorDetail {
    pub code: u16,
    pub message: String,
    pub status: Option<String>,
}

// ─── Helper Methods ──────────────────────────────────────────

impl Content {
    /// Create a user content block.
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            parts: vec![Part { text: text.into() }],
        }
    }

    /// Create a model content block.
    pub fn model(text: impl Into<String>) -> Self {
        Self {
            role: "model".to_string(),
            parts: vec![Part { text: text.into() }],
        }
    }

    /// Create a system instruction content block (no role needed for system_instruction field).
    pub fn system(text: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(), // role is ignored for system_instruction
            parts: vec![Part { text: text.into() }],
        }
    }
}

impl GeminiResponse {
    /// Extract the text from the first candidate, if available.
    pub fn text(&self) -> Option<String> {
        self.candidates
            .as_ref()?
            .first()?
            .content
            .as_ref()?
            .parts
            .first()
            .map(|p| p.text.clone())
    }

    /// Check if the prompt was blocked by safety filters.
    pub fn is_blocked(&self) -> bool {
        self.prompt_feedback
            .as_ref()
            .and_then(|f| f.block_reason.as_ref())
            .is_some()
    }
}
