use std::path::{Path, PathBuf};
use glib::user_data_dir;
use std::sync::Arc;
use anyhow::Error;
use rusqlite as sqlite;
use rusqlite::Connection;
use super::lollypop_types::tracks::Track;

#[derive(Debug)]
pub struct LollypopManager {
	_file_path : Arc<PathBuf>,
	connection: Connection,
}

impl LollypopManager {
	/// Right now this is just boilerplate.
	///
	/// This may get more complex later, so...
	pub fn new<P>(file_path : P) -> Result<Self, Error>
	where P : AsRef<Path> {
		let file_path = Arc::from(file_path.as_ref().to_path_buf());
		let connection = Self::open_connection(&*file_path)?;
		Ok(Self { _file_path: file_path, connection })
	}

	pub fn get_user_path() -> PathBuf {
		user_data_dir().join("lollypop/lollypop.db")
	}

	fn open_connection(path : impl AsRef<Path>) -> Result<Connection, Error> {
		Ok(Connection::open_with_flags(path, sqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?)
	}

	/// Might make a more "allocation friendly" version of this.
	pub fn get_songs_by_name(&self, target : &str) -> Result<Vec<Track>, Error> {
		let mut statement = self.connection.prepare(&Self::make_track_query(target))?;
		let mut rows = statement.query([])?;

		let mut tracks = Vec::new();
		while let Some(record) = rows.next()? {
			tracks.push(Track::deserialize(record)?)
		}

		Ok(tracks)
	}

	pub fn get_top_result(&self, target : &str) -> Result<Option<Track>, Error> {
		let mut statement = self.connection.prepare(&Self::make_track_query(target))?;
		let mut rows = statement.query([])?;

		Ok(if let Some(top_result) = rows.next()? {
			Some(Track::deserialize(top_result)?)
		} else {
			None
		})
	}

	fn make_track_query(target : &str) -> String {
		format!(r"
		SELECT *,
		CASE
			WHEN name = '{target}'        THEN 3
			WHEN name LIKE '{target}%'    THEN 2
			WHEN name LIKE '%{target}%'   THEN 1
			ELSE 0
		END AS relevance_score
		FROM tracks
		WHERE name LIKE '%{target}%'
		ORDER BY relevance_score DESC;")
	}

}

impl Default for LollypopManager {
	/// I don't recommend using `default` yet, since it panics!
	fn default() -> Self {
		let file_path : Arc<PathBuf> = Self::get_user_path().into();
		let connection = Self::open_connection(&*file_path).unwrap();
		Self { _file_path: file_path, connection }
	}
}
