use std::path::{Path, PathBuf};
use glib::user_data_dir;
use std::sync::Arc;
use anyhow::Error;
use rusqlite as sqlite;
use rusqlite::Connection;

#[derive(Debug)]
pub struct LollypopManager {
	file_path : Arc<PathBuf>,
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
		Ok(Self { file_path, connection })
	}

	pub fn get_user_path() -> PathBuf {
		user_data_dir().join("lollypop/lollypop.db")
	}

	fn open_connection(path : impl AsRef<Path>) -> Result<Connection, Error> {
		Ok(Connection::open_with_flags(path, sqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?)
	}

	pub fn get_songs_by_name(&mut self, target : &str) -> Result<(), Error> {
		let mut statement = self.connection.prepare(&format!(r"
		SELECT *,
		CASE
			WHEN name = '{target}'        THEN 3
			WHEN name LIKE '{target}%'    THEN 2
			WHEN name LIKE '%{target}%'   THEN 1
			ELSE 0
		END AS relevance_score
		FROM tracks
		WHERE name LIKE '%{target}%'
		ORDER BY relevance_score DESC;"))?;
		let mut rows = statement.query([])?;

		//let mut records = vec![];
		while let Some(record) = rows.next()? {
			println!("{record:?}")
		}

		;Ok(())
	}
}

impl Default for LollypopManager {
	/// I don't recommend using `default` yet, since it panics!
	fn default() -> Self {
		let file_path : Arc<PathBuf> = dbg!(Self::get_user_path().into());
		let connection = Self::open_connection(&*file_path).unwrap();
		Self { file_path, connection }
	}
}