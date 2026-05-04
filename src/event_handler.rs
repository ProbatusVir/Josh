use serenity::all::Message;
use serenity::client::{Context, EventHandler};
use crate::get_all_commands;

pub(crate) struct Handler {}



/// TODO: Implement ~reload
#[serenity::async_trait]
impl EventHandler for Handler {
	async fn message(&self, ctx: Context, msg: Message) {
		println!("message: \"{}\"", msg.content);
		match msg.content.as_str() {
			"~ping" => {
				dbg!("Yay!!!");
				let _ = msg.channel_id.say(&ctx, "Pong!").await;
			}

			"~reload" => {
				let _ = msg.channel_id.say(&ctx, "Reloading...").await;
				let _commands = poise::builtins::create_application_commands(&get_all_commands());
			}

			_ => {}
		}
	} // fn message
} // impl EventHandler
