use std::sync::Arc;
use chrono::{DateTime, Local};
use std::collections::HashMap;
use tokio::sync::{Mutex, RwLock};
use crate::guild_state::GuildState;
use poise::serenity_prelude::GuildId;
use anyhow::Error; // FIXME: Just make the things generics here...
use poise::Context;
use crate::guild_state::GuildStateError;


/// FIXME: Arcs may not be strictly necessary
pub(crate) struct GlobalState {
    start_time  : Arc<DateTime<Local>>,
    /// an atomically-reference-counted pointer to a read/write-lock
    /// for a hashmap containing a mutual-exclusion to the state
    /// of each guild.
    guild_states: Arc<RwLock<HashMap<GuildId, Arc<Mutex<GuildState>>>>>,
}

impl GlobalState {
    pub(crate) fn new() -> Self {
        Self {
            start_time  : Arc::new(Local::now()),
            guild_states: Default::default(),
        }
    }

    pub(crate) fn get_start_time(&self) -> DateTime<Local> {
            *self.start_time
    }

    /// This can only fail if the guild doesn't have an ID (should be impossible if we have a
    /// context...)
    pub(crate) async fn get_guild_state(&self, ctx : &Context<'_, GlobalState, Error>) -> Result<Arc<Mutex<GuildState>>, GuildStateError> {
        if let Some(guild_id) = ctx.guild_id() {
        if let Some(found_guild) = self.guild_states.read().await
            .get(&guild_id) {
                Ok(found_guild.clone())
            } else {
                let new_state : Arc<Mutex<GuildState>> = Default::default();
                let _ = self.guild_states.write().await.insert(guild_id, new_state.clone());
                Ok(new_state)
            }
        } else {
            Err(GuildStateError::NoGuildID)?
        }
    }
}


