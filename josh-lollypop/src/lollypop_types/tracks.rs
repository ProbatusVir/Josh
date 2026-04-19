use anyhow::Error;
use glib::KeyFile;
use rusqlite;
use rusqlite::Row;
/*
0|id|INTEGER|0||1
1|name|TEXT|1||0
2|uri|TEXT|1||0
3|duration|INT|0||0
4|tracknumber|INT|0||0
5|discnumber|INT|0||0
6|discname|TEXT|0||0
7|album_id|INT|1||0
8|year|INT|0||0
9|timestamp|INT|0||0
10|popularity|INT|1||0
11|loved|INT|1|0|0
12|rate|INT|1||0
13|ltime|INT|1||0
14|mtime|INT|1||0
15|storage_type|INT|1||0
16|mb_track_id|TEXT|0||0
17|lp_track_id|TEXT|0||0
18|bpm|DOUBLE|0||0
 */

type Int = i64;
type Text = String;
type Double = f64; // it's a given.

#[derive(Debug, Clone)]
pub struct Track {
	pub _id : Int,
	pub name : Text,
	pub uri : Text,
	pub duration : Int,
	pub _tracknumber : Int,
	pub _discnumber : Int,
	pub _discname : Text,
	pub album_id : Int,
	pub year : Option<Int>,
	pub timestamp : Option<Int>,
	pub _popularity : Int,
	pub loved : Int, // actually a bool
	pub rate : Int, // bitrate?
	pub ltime : Int, // Listen time (last listen, pretty sure, not cumulative)
	pub mtime : Int, // last Modified Time
	pub storage_type : Int, // filetype?
	pub _mb_track_id : Text, // MusicBrainz id
	pub _lp_track_id : Text, // Lollypop id
	pub bpm : Option<Double>,
}

impl Track {
	pub fn deserialize(row : &Row) -> Result<Self, Error> {
		Ok(Self {
			_id: row.get(0)?,
			name: row.get(1)?,
			uri: row.get(2)?,
			duration:  row.get(3)?,
			_tracknumber:  row.get(4)?,
			_discnumber:  row.get(5)?,
			_discname: row.get(6)?,
			album_id:  row.get(7)?,
			year:  row.get(8)?,
			timestamp:  row.get(9)?,
			_popularity:  row.get(10)?,
			loved:  row.get(11)?,
			rate:  row.get(12)?,
			ltime:  row.get(13)?,
			mtime:  row.get(14)?,
			storage_type:  row.get(15)?,
			_mb_track_id: row.get(16)?,
			_lp_track_id: row.get(17)?,
			bpm: row.get(18)?,
		})
	} // fn deserialize
}