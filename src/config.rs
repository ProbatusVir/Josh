use std::borrow::Cow;
use serde::{Deserialize, Serialize};
use serde_json;
use std::fs::File;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct JoshConfig {
	key : Option<String>,
	test_guild_id : Option<u64>,
}

impl JoshConfig {
	pub fn new<P>(config_file : Option<P>) -> Self
	where P : AsRef<Path> {
		match config_file {
			Some(file_path) => {
				match Self::new_provided_file(file_path) {
					Ok(config) => { config }
					// if something goes wrong, just go to default
					Err(_) => { Self::default() }
				}
			}
			// if there's nothing to read, just go to default
			None => { Self::default() }
		}
	}

	pub fn new_provided_file<P>(config_file : P) -> Result<Self, std::io::Error>
	where P : AsRef<Path> {
		let config = if std::fs::exists(&config_file)? {
			let file = File::open(&config_file)?;
			serde_json::from_reader(&file)?
		} else {
			// if the provided file does not exist, we can't read it. Go to default.
			Self::default()
		};

		Ok(config)
	}

	pub fn write_to_file<P>(&self, config_file : P) -> Result<(), std::io::Error>
	where P : AsRef<Path> {

		let mut file = File::create(config_file)?;
		serde_json::to_writer(&mut file, self)?;

		Ok(())
	}

	pub fn key(&self) -> Option<Cow<'_, str>> {
		Some(Cow::Borrowed(self.key.as_deref()?))
	}

	pub fn test_guild_id(&self) -> Option<u64> {
		self.test_guild_id
	}
}


impl Default for JoshConfig {
	fn default() -> Self {
		JoshConfig {
			key: None,
			test_guild_id: None,
		}
	}
}