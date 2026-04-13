use serde::Deserialize;
use std::path::Path;

/// Root application configuration loaded from `config.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub bot: BotConfig,
    pub gemini: GeminiConfig,
    pub conversation: ConversationConfig,
}

/// Bot-level settings.
#[derive(Debug, Clone, Deserialize)]
pub struct BotConfig {
    /// Custom status displayed on the bot's profile.
    pub status: String,
}

/// Gemini API configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct GeminiConfig {
    /// Model identifier (e.g., "gemini-2.0-flash").
    pub model: String,

    /// Maximum number of tokens in the response.
    pub max_tokens: u32,

    /// Sampling temperature (0.0–2.0).
    pub temperature: f32,

    /// Nucleus sampling threshold (0.0–1.0).
    pub top_p: f32,

    /// System instruction text to set the AI's persona.
    pub system_instruction: String,
}

/// Conversation memory configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct ConversationConfig {
    /// Maximum number of messages retained per channel.
    pub max_history: usize,

    /// Minutes of inactivity before a conversation is cleared.
    pub timeout_minutes: u64,
}

impl AppConfig {
    /// Load configuration from a TOML file at the given path.
    ///
    /// # Errors
    /// Returns an error if the file cannot be read or parsed.
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path.as_ref())
            .map_err(|e| anyhow::anyhow!("Failed to read config file {:?}: {}", path.as_ref(), e))?;

        let config: AppConfig = toml::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse config file: {}", e))?;

        config.validate()?;
        Ok(config)
    }

    /// Validate configuration values are within acceptable ranges.
    fn validate(&self) -> anyhow::Result<()> {
        if self.gemini.temperature < 0.0 || self.gemini.temperature > 2.0 {
            anyhow::bail!("gemini.temperature must be between 0.0 and 2.0");
        }
        if self.gemini.top_p < 0.0 || self.gemini.top_p > 1.0 {
            anyhow::bail!("gemini.top_p must be between 0.0 and 1.0");
        }
        if self.gemini.max_tokens == 0 {
            anyhow::bail!("gemini.max_tokens must be greater than 0");
        }
        if self.conversation.max_history == 0 {
            anyhow::bail!("conversation.max_history must be greater than 0");
        }
        if self.gemini.model.is_empty() {
            anyhow::bail!("gemini.model must not be empty");
        }
        Ok(())
    }
}
