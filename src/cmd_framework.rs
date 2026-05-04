use std::fmt::{Display, Formatter};
use chrono::{Local, };
use anyhow::Error;
use poise::{command, Context, CreateReply};
use songbird::tracks::Track;
use crate::global_state::GlobalState;
use poise::serenity_prelude::model::channel::Attachment;
use songbird::{Call, Event, Songbird, TrackEvent };
use std::sync::Arc;
use poise::serenity_prelude::{GuildId, ChannelId};
use poise::serenity_prelude::prelude::Mutex;
use songbird::input::{File, };
use crate::music_queue::{MusicQueueEventHandler, QueueError};

type Ctx<'a> = Context<'a, GlobalState, Error>;

/// Find out how long the bot's been running!
#[command(slash_command)]
pub(crate) async fn uptime(ctx : Ctx<'_>) -> Result<(), Error> {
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
pub(crate) async fn say(ctx : Ctx<'_>,
						#[description = "What should I say?"] thing_to_say : String) -> Result<(), Error> {
	ctx.say(thing_to_say).await?;
	Ok(())
}

/// Write Pig-Latin!
#[command(slash_command, rename="pig-latin")]
pub(crate) async fn pig_latin(ctx : Ctx<'_>,
							#[description = "What to pig-latinize"] phrase : String) -> Result<(), Error> {


	let words = phrase.split(" ");
	let mut new_phrase = String::default();
	for word in words {
		let mut new_word = word.to_owned();
		let first_letter = word.chars().next().unwrap_or_default();
		new_word.push(first_letter);
		new_word += if "aeiouAEIOU".contains(first_letter) { "yay" } else { "ay" };
		new_word.push(' ');
		new_phrase.push_str(&new_word[1..]);
	}

	ctx.reply(new_phrase).await?;

	Ok(())
}

/// Play.
#[command(slash_command)]
pub(crate) async fn play(ctx : Ctx<'_>,
                        #[description = "Accepts a YT link or a search"] yt_query : String) -> Result<(), Error> {
    let call = join_internal(ctx).await?;

    let db = josh_lollypop::db_manager::LollypopManager::default();
    let tracks = db.get_songs_by_name(&yt_query)?;

    match tracks.first() {
        Some(track) =>  {
            // FIXME: I think we can make this cheaper with a Box with explicit lifetime annotation
            //        Let's not have any std::io errors.
            let uri = track.uri.clone().strip_prefix("file://").ok_or(std::io::Error::other("Weird URI"))?.to_owned();
            let track_file = File::new(uri);

            ctx.reply(format!("Now queueing: \"{}\"", track.name)).await?;


            let track = Track::from(track_file);

            // FIXME: This is the PoC
            // acquire the queue
            {
                let guild_state = ctx.data().get_guild_state(&ctx).await?;
                let mut guild_lock = guild_state.lock().await;
                guild_lock.push_back(track);
            }

            let guild_state = ctx.data().get_guild_state(&ctx).await?;
            
            let track = {
                let mut guild_lock = guild_state.lock().await;
                

                if let Some(track) = guild_lock.pop_front() {
                    track
                } else {
                    Err(QueueError::QueueEmpty)?
                }
            };

            let _handle = {
                let mut call_lock = call.lock().await;
                call_lock.play(track)
            };

            let _ = _handle.add_event(Event::Track(TrackEvent::End), MusicQueueEventHandler { guild_state });
        }
        None => {
            // FIXME: Get the song from somewhere else.
            Err(std::io::Error::other("Song not found..."))?
        }
    }

    Ok(())
}

/// Play a file! WIP
#[command(slash_command, rename="play-file")]
pub(crate) async fn play_file(ctx : Ctx<'_>,
                             #[description = "Please attach a file"] file : Attachment) -> Result<(), Error> {
    dbg!(file);	
    ctx.send(
            CreateReply::default()
                    .content("Not implemented yet!")
                    .ephemeral(true)
    ).await?;
    Ok(())
}


/// Clear the queue.
#[command(slash_command, rename="clear-queue")]
pub(crate) async fn clear_queue(ctx : Ctx<'_>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// The bot silently joins the call.
#[command(slash_command, guild_only)]
pub(crate) async fn join(ctx : Ctx<'_>) -> Result<(), Error> {
    let (guild_id, channel_id, manager) = get_songbird_ctx(ctx).await?;
    manager.join(guild_id, channel_id).await?;

    ctx.reply(format!("Joined {}", channel_id.name(ctx).await.unwrap_or("???unknown???".to_string()))).await?;


    Ok(())
}

async fn get_songbird_ctx(ctx : Ctx<'_>) -> Result<(GuildId, ChannelId, Arc<Songbird>), Error> {
    let guild_id = ctx.guild_id().ok_or(JoinError::NoGuild)?;

    let channel_id = {
            // guild must be dropped before we hit an await.
            let guild = ctx.guild().ok_or(JoinError::NoGuild)?;
            let voice_states = guild.voice_states.get(&ctx.author().id).ok_or(JoinError::NoVoiceState)?;
            voice_states.channel_id.ok_or(JoinError::NoChannelID)?
    };

    let manager = songbird::get(ctx.serenity_context())
            .await.ok_or(JoinError::SerenityError)?;

    Ok((guild_id, channel_id, manager))
}

async fn join_internal(ctx : Ctx<'_>) -> Result<Arc<Mutex<Call>>, Error> {
    let (guild_id, channel_id, manager) = get_songbird_ctx(ctx).await?;
    let call = manager.join(guild_id, channel_id).await?;

    Ok(call)
}

/// Pause.
#[command(slash_command)]
pub(crate) async fn pause(ctx : Ctx<'_>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// Get the queue.
#[command(slash_command)]
pub(crate) async fn queue(ctx : Ctx<'_>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// Resume.
#[command(slash_command)]
pub(crate) async fn resume(ctx : Ctx<'_>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

/// Get the top result of YouTube search
#[command(slash_command)]
pub(crate) async fn search(ctx : Ctx<'_>,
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
pub(crate) async fn skip(ctx : Ctx<'_>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}


/// Stop something???.
#[command(slash_command)]
pub(crate) async fn stop(ctx : Ctx<'_>) -> Result<(), Error> {
	ctx.send(
		CreateReply::default()
			.content("Not implemented yet!")
			.ephemeral(true)
	).await?;
	Ok(())
}

#[derive(Copy, Clone, Debug)]
enum JoinError {
	NoGuild,
	NoVoiceState,
	NoChannelID,
	SerenityError,
}

impl Display for JoinError {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		match self {
			JoinError::NoGuild => { "Join request did not come from a valid guild!" }
			JoinError::NoVoiceState => { "Join request guild had no voice states!" }
			JoinError::NoChannelID => { "No call to join!" }
			JoinError::SerenityError => { "Could not get serenity context!" }
		}.fmt(f)
	}
}

impl std::error::Error for JoinError {}


