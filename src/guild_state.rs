use crate::music_queue::QueueError;
use songbird::tracks::Track;

use crate::music_queue::MusicQueue;

#[derive(Default, Debug)]
pub(crate) struct GuildState {
    queue : MusicQueue,
}


#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub(crate) enum GuildStateError {
    NoGuildID,
    GuildDoesNotExist,
}

#[allow(dead_code)]
impl GuildState {
    pub fn pause_queue(&mut self) -> Result<(), QueueError> {
        // This pop/push from/to the front is actually really cheap.
        if let Some(current_track) = self.queue.pop_front() {
            self.queue.push_front(current_track.pause());
            Ok(())
        } else {
            Err(QueueError::QueueEmpty)
        }
    }

    pub fn resume_queue(&mut self) -> Result<(), QueueError> {
        // This pop/push from/to the front is actually really cheap.
        if let Some(current_track) = self.queue.pop_front() {
            self.queue.push_front(current_track.play());
            Ok(())
        } else { 
            Err(QueueError::QueueEmpty)
        }
    }

    pub fn push_back(&mut self, track : Track) {
        self.queue.push_back(track)
    }

    pub fn remove(&mut self, idx : usize) {
        self.queue.remove(idx);
    }

    pub fn skip(&mut self) {
        todo!("Can't skip yet....")
    }

    pub fn pop_front(&mut self) -> Option<Track> {
        self.queue.pop_front()
    }

}

impl std::fmt::Display for GuildStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GuildStateError::NoGuildID => "No GuildID!".fmt(f),
            GuildStateError::GuildDoesNotExist => "Guild does not exist!".fmt(f),
        }
    }
}

impl std::error::Error for GuildStateError {}
