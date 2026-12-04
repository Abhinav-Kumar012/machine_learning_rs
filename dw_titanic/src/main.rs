use curl::easy::Easy;
use std::{
	env,
	fs::{File, create_dir_all},
	io::{self, Write},
	path::Path,
};

const URL_TITANIC: &str = "https://www.kaggle.com/api/v1/datasets/download/yasserh/titanic-dataset";
const FILE_PATH: &str = "data/titanic/titanic.zip";

// custom error wrapper
#[derive(Debug)]
enum MyErrors {
	CurlError(curl::Error),
	IoError(io::Error),
}

/*
setting options using the following command
```sh
curl -L -o <path> <url> --libcurl -
```
prints the c code for libcurl binding to stdout of the command `curl -L -o <path> <url>`
*/

fn set_options(url: impl AsRef<str>) -> Result<Easy, curl::Error> {
	let mut easy = Easy::new();
	easy.url(url.as_ref())?;
	easy.follow_location(true)?;
	easy.tcp_keepalive(true)?;
	easy.max_redirections(50)?;
	Ok(easy)
}

// create file and path if not exist
fn create_path_file(path: impl AsRef<Path>) -> io::Result<File> {
	if let Some(parent) = path.as_ref().parent() {
		create_dir_all(parent)?;
	};
	let mut file = File::create(path)?;
	Ok(file)
}

//perform the download and transfer to file propigate errors if necessary
fn dwload(
	file_path: impl AsRef<Path>,
	url: impl AsRef<str>,
) -> Result<(), MyErrors> {
	let mut easy = set_options(url).map_err(|e| MyErrors::CurlError(e))?;
	let mut file = create_path_file(file_path).map_err(|e| MyErrors::IoError(e))?;
	let mut tf = easy.transfer();
	tf.write_function(|data| {
		file.write_all(data).unwrap();
		Ok(data.len())
	})
	.map_err(|e| MyErrors::CurlError(e))?;
	tf.perform().map_err(|e| MyErrors::CurlError(e))?;
	Ok(())
}
fn main() {
	let mut fp = FILE_PATH;
	let mut url_res = URL_TITANIC;
	let args: Vec<String> = env::args().skip(1).take(2).collect();
	if args.len() == 2 {
		fp = &args[1];
		url_res = &args[0];
	}
	match dwload(fp, url_res) {
		Ok(()) => (),
		Err(e) => eprintln!("{:#?}", e),
	};
}
