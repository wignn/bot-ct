use super::{Context, Error};

/// Clear your conversation history with Kucing Raja.
#[poise::command(slash_command, prefix_command, rename = "clear")]
pub async fn clear(ctx: Context<'_>) -> Result<(), Error> {
    let data = ctx.data();
    let user_id = ctx.author().id;

    let had_history = data.conversations.clear(user_id).await;

    if had_history {
        ctx.say("Conversation history kamu telah direset.").await?;
    } else {
        ctx.say("Kamu belum punya conversation history.").await?;
    }

    Ok(())
}
