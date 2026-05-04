pub mod db_manager;
pub mod lollypop_types;

#[cfg(test)]
mod tests {
	use anyhow::Error;
	use super::db_manager;

	#[test]
	fn idk() -> Result<(), Error> {
		let mut manager = db_manager::LollypopManager::default();
		manager.get_songs_by_name("sara smile")
	}
}
