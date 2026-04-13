mod commands;
mod config;
mod conversation;
mod gemini;
mod handler;

use std::sync::Arc;

use anyhow::Context as _;
use poise::serenity_prelude as serenity;
use tracing::info;

/// Shared application state accessible everywhere.
#[derive(Clone)]
pub struct Data {
    pub gemini: gemini::GeminiClient,
    pub conversations: conversation::ConversationStore,
    pub config: config::AppConfig,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── Load environment variables ───────────────────────────
    dotenvy::dotenv().ok();

    // ── Initialize logging ───────────────────────────────────
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kucing_raja=info,poise=warn,serenity=warn".into()),
        )
        .with_target(false)
        .init();

    info!("Kucing Raja starting up...");

    // ── Load configuration ───────────────────────────────────
    let app_config = config::AppConfig::load("config.toml")
        .context("Failed to load config.toml")?;

    info!(
        model = %app_config.gemini.model,
        temperature = %app_config.gemini.temperature,
        max_history = %app_config.conversation.max_history,
        "Configuration loaded"
    );

    // ── Read secrets from environment ────────────────────────
    let discord_token = std::env::var("DISCORD_TOKEN")
        .context("DISCORD_TOKEN not set — add it to .env file")?;

    let gemini_api_key = std::env::var("GEMINI_API_KEY")
        .context("GEMINI_API_KEY not set — add it to .env file")?;

    // ── Initialize services ──────────────────────────────────
    let gemini_client = gemini::GeminiClient::new(
        gemini_api_key,
        app_config.gemini.clone(),
    );

    let conversation_store = conversation::ConversationStore::new(
        app_config.conversation.max_history,
        app_config.conversation.timeout_minutes,
    );

    let data = Data {
        gemini: gemini_client,
        conversations: conversation_store,
        config: app_config.clone(),
    };

    let data_for_events = data.clone();

    // ── Build Poise framework ────────────────────────────────
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: commands::all(),
            on_error: |error| Box::pin(handler::on_error(error)),
            event_handler: |ctx, event, _framework, _data| {
                Box::pin(async move {
                    // We handle messages via the serenity event handler below
                    // This is kept for potential future poise events
                    let _ = (ctx, event);
                    Ok(())
                })
            },
            ..Default::default()
        })
        .setup(move |ctx, ready, framework| {
            let data = data.clone();
            Box::pin(async move {
                info!(
                    "{} is online! Connected to {} guild(s)",
                    ready.user.name,
                    ready.guilds.len()
                );

                // Register slash commands globally
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                info!("Slash commands registered globally");

                // Set bot status
                let status = &data.config.bot.status;
                ctx.set_activity(Some(serenity::ActivityData::custom(status)));
                info!("Status set to: {}", status);

                // Start conversation cleanup task
                let conversations = data.conversations.clone();
                tokio::spawn(async move {
                    let mut interval = tokio::time::interval(std::time::Duration::from_secs(300));
                    loop {
                        interval.tick().await;
                        conversations.cleanup_expired().await;
                    }
                });

                Ok(data)
            })
        })
        .build();

    // ── Build Discord client ─────────────────────────────────
    let intents = serenity::GatewayIntents::non_privileged()
        | serenity::GatewayIntents::MESSAGE_CONTENT;

    let mut client = serenity::ClientBuilder::new(&discord_token, intents)
        .framework(framework)
        .event_handler(MentionHandler {
            data: Arc::new(data_for_events),
        })
        .await
        .context("Failed to create Discord client")?;

    // ── Start the bot ────────────────────────────────────────
    info!("Connecting to Discord...");
    client.start().await.context("Discord client error")?;

    Ok(())
}

/// Serenity event handler that listens for @mentions.
struct MentionHandler {
    data: Arc<Data>,
}

#[serenity::async_trait]
impl serenity::EventHandler for MentionHandler {
    async fn message(&self, ctx: serenity::Context, msg: serenity::Message) {
        handler::handle_message(&ctx, &msg, &self.data).await;
    }
}