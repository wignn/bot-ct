use poise::serenity_prelude as serenity;
use tracing::error;

use crate::Data;

type Error = Box<dyn std::error::Error + Send + Sync>;

/// Global error handler for command failures.
pub async fn on_error(error: poise::FrameworkError<'_, Data, Error>) {
    match error {
        poise::FrameworkError::Command { error, ctx, .. } => {
            error!(?error, "Error in command /{}", ctx.command().name);
            let _ = ctx.say(format!("Terjadi error: {}", error)).await;
        }
        poise::FrameworkError::ArgumentParse { error, ctx, .. } => {
            let _ = ctx
                .say(format!("Argumen tidak valid: {}", error))
                .await;
        }
        poise::FrameworkError::MissingBotPermissions {
            missing_permissions,
            ctx,
            ..
        } => {
            let _ = ctx
                .say(format!(
                    "Bot butuh permission: `{}`",
                    missing_permissions
                ))
                .await;
        }
        poise::FrameworkError::Setup { error, .. } => {
            error!(?error, "Failed during bot setup");
            panic!("Setup failed: {:?}", error);
        }
        other => {
            if let Err(e) = poise::builtins::on_error(other).await {
                error!(?e, "Error handling error event");
            }
        }
    }
}

/// Handle incoming messages — respond when the bot is mentioned.
pub async fn handle_message(
    ctx: &serenity::Context,
    msg: &serenity::Message,
    data: &Data,
) {
    // Ignore bots
    if msg.author.bot {
        return;
    }

    // Check if the bot is mentioned
    let bot_id = ctx.cache.current_user().id;
    let mentioned = msg.mentions.iter().any(|u| u.id == bot_id);

    if !mentioned {
        return;
    }

    // Strip the mention from the message to get the actual prompt
    let content = msg.content
        .replace(&format!("<@{}>", bot_id), "")
        .replace(&format!("<@!{}>", bot_id), "")
        .trim()
        .to_string();

    if content.is_empty() {
        let _ = msg.reply(&ctx.http, "Tag aku dengan pesan untuk mulai chat.").await;
        return;
    }

    // Show typing indicator
    let typing = msg.channel_id.start_typing(&ctx.http);

    let user_id = msg.author.id;

    // Push user message and get full history
    let history = data.conversations.push_and_get(user_id, &content).await;

    match data.gemini.chat(history).await {
        Ok(response) => {
            // Save model response to history
            data.conversations
                .push_model_response(user_id, &response)
                .await;

            // Send response, splitting if needed
            if let Err(e) = send_reply(ctx, msg, &response).await {
                error!(?e, "Failed to send reply");
            }
        }
        Err(e) => {
            error!(?e, "Gemini API error");
            let _ = msg
                .reply(&ctx.http, format!("Gagal mendapatkan response: {}", e))
                .await;
        }
    }

    drop(typing);
}

/// Send a reply, splitting into multiple messages if it exceeds Discord's 2000 char limit.
async fn send_reply(
    ctx: &serenity::Context,
    msg: &serenity::Message,
    text: &str,
) -> Result<(), serenity::Error> {
    const MAX_LEN: usize = 2000;

    if text.len() <= MAX_LEN {
        msg.reply(&ctx.http, text).await?;
        return Ok(());
    }

    let chunks = split_text(text, MAX_LEN);
    for (i, chunk) in chunks.iter().enumerate() {
        if i == 0 {
            msg.reply(&ctx.http, chunk).await?;
        } else {
            msg.channel_id
                .say(&ctx.http, chunk)
                .await?;
        }
    }

    Ok(())
}

/// Split text into chunks respecting line boundaries.
fn split_text(text: &str, max_len: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();

    for line in text.lines() {
        if current.len() + line.len() + 1 > max_len {
            if !current.is_empty() {
                chunks.push(current.trim_end().to_string());
                current = String::new();
            }
            if line.len() > max_len {
                let mut remaining = line;
                while remaining.len() > max_len {
                    let split_at = remaining[..max_len]
                        .rfind(' ')
                        .unwrap_or(max_len);
                    chunks.push(remaining[..split_at].to_string());
                    remaining = remaining[split_at..].trim_start();
                }
                current.push_str(remaining);
                current.push('\n');
            } else {
                current.push_str(line);
                current.push('\n');
            }
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }

    if !current.trim().is_empty() {
        chunks.push(current.trim_end().to_string());
    }

    chunks
}
