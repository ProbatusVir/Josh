use std::collections::VecDeque;
use std::sync::Arc;
use songbird::{Event, EventContext};
use songbird::tracks::Track;
use songbird::events::EventHandler;
use std::fmt::{Debug, Display};
use std::boxed::Box;
use tokio::sync::Mutex;

use crate::guild_state::GuildState;

#[derive(Default)]
pub(crate) struct MusicQueue(VecDeque<Track>);

pub(crate) struct MusicQueueEventHandler {
    pub guild_state : Arc<Mutex<GuildState>>,
}

impl EventHandler for MusicQueueEventHandler {
    #[doc = " Respond to one received event."]
    #[allow(mismatched_lifetime_syntaxes,clippy::type_complexity,clippy::type_repetition_in_bounds)]
    fn act<'life0,'life1,'life2,'async_trait>(&'life0 self,_ctx: &'life1 EventContext<'life2>) ->  ::core::pin::Pin<Box<dyn ::core::future::Future<Output = Option<Event> > + ::core::marker::Send+'async_trait> >where 'life0:'async_trait,'life1:'async_trait,'life2:'async_trait,Self:'async_trait {
        let async_closure = async move || { 
            let mut guild_state_lock = self.guild_state.lock().await;
            let _previous_track = guild_state_lock.pop_front();

            // If this is an error, the queue is empty
            // TODO: Handle this case
            if guild_state_lock.resume_queue().is_ok() {
                println!("The next song will now play.")
            } else {
                println!("The queue has finished.")
            }

            None
        };

        Box::pin(async_closure())
    }
}


impl MusicQueue {
    pub fn push_back(&mut self, track : Track) {
        self.0.push_back(track);
    }

    pub fn remove(&mut self, idx : usize) {
        self.0.remove(idx);
    }

    pub fn push_front(&mut self, track : Track) { 
        self.0.push_front(track)
    }

    pub fn pop_front(&mut self) -> Option<Track> {
        self.0.pop_front()
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum QueueError {
    QueueEmpty,
}

impl std::error::Error for QueueError {}

impl Display for QueueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QueueError::QueueEmpty => Display::fmt("Music queue is empty!", f),
        }
    }
}

impl Debug for MusicQueue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, _track) in self.0.iter().enumerate() {
            writeln!(f, "track: {i}")?;
        }

        Ok(())
    }
}
