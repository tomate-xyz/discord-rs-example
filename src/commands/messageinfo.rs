use super::{Context, Error};
use poise::CreateReply;
use poise::serenity_prelude::{CreateAttachment, json};

/// Inspect a message's raw JSON data
#[poise::command(context_menu_command = "Message info")]
pub async fn messageinfo(
  ctx: Context<'_>,
  message: poise::serenity_prelude::Message,
) -> Result<(), Error> {
  let json = json::to_string_pretty(&message)?;
  let attachment = CreateAttachment::bytes(json.into_bytes(), "message.json");

  ctx
    .send(
      CreateReply::default()
        .attachment(attachment)
        .ephemeral(true),
    )
    .await?;

  Ok(())
}
