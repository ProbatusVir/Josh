use glib::KeyFile;
use rusqlite;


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
	_id : Int,
	name : Text,
	uri : Text,
	duration : Int,
	_tracknumber : Int,
	_discnumber : Int,
	_discname : Text,
	album_id : Int,
	year : Int,
	timestamp : Int,
	_popularity : Int,
	loved : Int, // actually a bool
	rate : Int, // bitrate?
	ltime : Int, // Listen time (last listen, pretty sure, not cumulative)
	mtime : Int, // last Modified Time
	storage_type : Int, // filetype?
	_mb_track_id : Text, // MusicBrainz id
	_lp_track_id : Text, // Lollypop id
	bpm : Double,
}