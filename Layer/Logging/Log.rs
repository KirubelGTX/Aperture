// Log.rs - writes Aperture messages to
// D:\Projects\Aperture\Logs\Aperture.log

use std::fs::{OpenOptions, create_dir_all};
use std::io::Write;

const LOG_FOLDER: &str = r"D:\Projects\Aperture\Logs";
const LOG_FILE: &str = r"D:\Projects\Aperture\Logs\Aperture.log";

// write_line: adds one line to the log file; calls create_dir_all, writeln.
pub fn write_line(message: &str) {
    let _ = create_dir_all(LOG_FOLDER);
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(LOG_FILE) {
        let _ = writeln!(file, "{message}");
    }
}