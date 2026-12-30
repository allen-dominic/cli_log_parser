mod log_entry;
use log_entry::{parse_line, ParseError };
use std::io::{self, BufRead, BufReader}; //stdin
use std::fs::File;

fn main() -> io::Result<()> { // io::Result<()> allows us to propagate file-open and read errors cleanly using the ?
    let file = File::open("data.txt")?;
    let mut reader = BufReader::new(file); //reads file
    let mut buf = String::new(); //create string buffer
    
    while reader.read_line(&mut buf)? > 0 { //0 indicates end of file
        let line = buf.trim_end();
        match parse_line(line) {
            Ok(entry) => {
                println!("\nTimestamp: {}", entry.timestamp);
                println!("Level: {}", entry.level);
                println!("Message: {}\n", entry.message);
            }
            Err(ParseError::MissingField) => println!("Missing field error!"),
            Err(ParseError::Blank) => println!("Blank value error!"),
        }
        buf.clear(); //clear buffer so next line doesn't append to it
    }
    Ok(())
}

