use std::sync::Arc;
use chrono::{DateTime, Local};

pub(crate) struct GlobalState {
	start_time : Arc<DateTime<Local>>,
}

impl GlobalState {
	pub(crate) fn new() -> Self {
		Self {
			start_time : Arc::new(Local::now()),
		}
	}

	pub(crate) fn get_start_time(&self) -> DateTime<Local> {
		*self.start_time
	}
}