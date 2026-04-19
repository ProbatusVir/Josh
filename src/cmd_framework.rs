use chrono::{ Local, };
use anyhow::Error;
use poise::{command, Context, CreateReply};
use crate::global_state::GlobalState;
use poise::serenity_prelude::model::channel::Attachment;
use songbird::Call;

/// Find out how long the bot's been running!
#[command(slash_command)]
pub(crate) async fn uptime(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	let data = ctx.data();
	let start_time = data.get_start_time();
	let uptime = Local::now() - start_time;
	let seconds_online = uptime.num_seconds();
	let start_timestamp = start_time.timestamp();

	ctx.say(format!("I came online at <t:{start_timestamp}:S>, and have been running for {seconds_online} seconds!!!")).await?;
	Ok(())
}

/// Make me say something!
#[command(slash_command)]
pub(crate) async fn say(ctx : Context<'_, GlobalState, Error>,
						#[description = "What should I say?"] thing_to_say : String) -> Result<(), Error> {
	ctx.say(thing_to_say).await?;
	Ok(())
}

/// Write Pig-Latin!
#[command(slash_command, rename="pig-latin")]
pub(crate) async fn pig_latin(ctx : Context<'_, GlobalState, Error>,
							#[description = "What to pig-latinize"] phrase : String) -> Result<(), Error> {


	let words = phrase.split(" ");
	let mut new_phrase = String::default();
	for word in words {
		let mut new_word = word.to_owned();
		let first_letter = word.chars().nth(0).unwrap_or_default();
		new_word.push(first_letter);
		new_word = new_word + if "aeiouAEIOU".contains(first_letter) { "yay" } else { "ay" };
		new_word.push(' ');
		new_phrase.push_str(&new_word[1..]);
	}

	ctx.reply(new_phrase).await?;

	Ok(())
}

/// Play.
#[command(slash_command)]
pub(crate) async fn play(ctx : Context<'_, GlobalState, Error>,
						#[description = "Accepts a YT link or a search"] yt_query : String) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// Play a file! WIP
#[command(slash_command, rename="play-file")]
pub(crate) async fn play_file(ctx : Context<'_, GlobalState, Error>,
							#[description = "Please attach a file"] file : Attachment) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}


/// Clear the queue.
#[command(slash_command, rename="clear-queue")]
pub(crate) async fn clear_queue(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// The bot silently joins the call.
#[command(slash_command)]
pub(crate) async fn join(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	return Ok(());

	if let Some(guild) = ctx.guild() {
		if let Some(voice_state) = guild.voice_states.get(&ctx.author().id) {
			if let Some(channel_id) = voice_state.channel_id {
				todo!("Erm, I forgorted what I was doing...");
			} else {
				ctx.reply("There was no channel to join.").await?;
			}
		} else {
			eprintln!("Could not get the voice state. Does this mean there were no voice channels?");
		}
	};

	/*ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())*/
}

/// Pause.
#[command(slash_command)]
pub(crate) async fn pause(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// Get the queue.
#[command(slash_command)]
pub(crate) async fn queue(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// Resume.
#[command(slash_command)]
pub(crate) async fn resume(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// Get the top result of YouTube search
#[command(slash_command)]
pub(crate) async fn search(ctx : Context<'_, GlobalState, Error>,
						#[description = "Text to search YouTube for"] query : String) -> Result<(), Error> {
	let lollypop = josh_lollypop::db_manager::LollypopManager::default();

	if let Some(result) = lollypop.get_top_result(&query)? {
		ctx.reply(format!("Found \"{}\"!", result.name)).await?;
	} else {
		ctx.reply("No matches found!").await?;
	}


	Ok(())
}

/// Skip the current song.
#[command(slash_command)]
pub(crate) async fn skip(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}


/// Stop something???.
#[command(slash_command)]
pub(crate) async fn stop(ctx : Context<'_, GlobalState, Error>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

