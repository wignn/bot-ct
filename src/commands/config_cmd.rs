use poise::serenity_prelude as serenity;

use super::{Context, Error};

/// View the current bot configuration.
#[poise::command(
    slash_command,
    prefix_command,
    rename = "botconfig",
    required_permissions = "MANAGE_GUILD"
)]
pub async fn botconfig(ctx: Context<'_>) -> Result<(), Error> {
    let data = ctx.data();
    let config = &data.config;

    let user_history = data.conversations.history_len(ctx.author().id).await;

    let embed = serenity::CreateEmbed::new()
        .title("Kucing Raja — Configuration")
        .color(0x6366F1)
        .field("Model", &config.gemini.model, true)
        .field("Temperature", format!("{:.1}", config.gemini.temperature), true)
        .field("Top-P", format!("{:.2}", config.gemini.top_p), true)
        .field("Max Tokens", config.gemini.max_tokens.to_string(), true)
        .field(
            "Max History",
            format!("{} messages", config.conversation.max_history),
            true,
        )
        .field(
            "Timeout",
            format!("{} min", config.conversation.timeout_minutes),
            true,
        )
        .field(
            "Your History",
            format!("{} messages", user_history),
            false,
        )
        .footer(serenity::CreateEmbedFooter::new(
            "Edit config.toml untuk mengubah konfigurasi",
        ));

    let reply = poise::CreateReply::default().embed(embed);
    ctx.send(reply).await?;

    Ok(())
}
