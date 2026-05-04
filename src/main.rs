use serenity::all::{ActivityData, GatewayIntents};
use crate::config::JoshConfig;
use anyhow::Error;
use poise::Command;
use serenity::all::OnlineStatus::Online;
use songbird::SerenityInit;
use crate::cmd_framework::{clear_queue, join, pause, pig_latin, play, play_file, queue, resume, say, search, skip, stop, uptime};
use crate::event_handler::Handler;
use crate::global_state::GlobalState;

mod config;
mod event_handler;
mod cmd_framework;
mod global_state;
mod guild_state;
mod music_queue;

#[tokio::main]
async fn main() -> Result<(), Error> {
        #[cfg(debug_assertions)]
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .init();
        

	let config_file_path = "config/config.json";

	let config = JoshConfig::new(Some(config_file_path));
	config.write_to_file(config_file_path)?;

	// may use the config at some point.
	let commands = get_all_commands();
	let _test_server_id = config.test_guild_id();

	let framework = poise::Framework::builder()
		.options(poise::FrameworkOptions {
			commands,
			.. Default::default()
		})
		.setup(move |ctx,_,_framework| {
			Box::pin(async move {

				#[cfg(debug_assertions)]
				if let Some(test_server_id) = _test_server_id {
                                        use serenity::all::GuildId;
                                        use poise::samples::register_in_guild;
					let test_server = GuildId::new(test_server_id);
					let fw_cmds = &_framework.options().commands;
					register_in_guild(&*ctx.http, fw_cmds, test_server).await.unwrap_or_else(|_| { eprintln!("Failed to register commands in test guild!"); } );
					let guild_name = ctx.http.get_guild(test_server).await?.name;
					println!("Registered to guild \"{guild_name}\" ({test_server_id})");
				}

				ctx.set_presence(Some(ActivityData::listening("Shinji whine")), Online);


				Ok(GlobalState::new()) }
			)
		})
		.build();

	// We're probably gonna change how we handle this.
	let mut client = if let Some(key) = config.key() {
		serenity::Client::builder(key, GatewayIntents::all())
			.event_handler(Handler {})
			.framework(framework)
			.register_songbird()
			.await?
	} else {
		panic!("We don't have a key!!!");
	};

	client.start().await?;


	Ok(())
}

pub(crate) fn get_all_commands() -> Vec<Command<GlobalState, Error>> {
	vec![
		clear_queue(),
		join(),
		pause(),
		pig_latin(),
		play(),
		play_file(),
		queue(),
		resume(),
		say(),
		search(),
		skip(),
		stop(),
         	uptime(),
	]
}

