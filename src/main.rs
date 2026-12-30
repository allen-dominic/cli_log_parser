mod log_entry;
use log_entry::{parse_line, ParseError };
use std::io::{self, BufRead, BufReader}; //stdin
use std::fs::File;
use std::collections::HashMap;

fn display_frequency_table(frequency_table: &HashMap<String, usize>) {
    println!("\nFrequency table:");
    for (level, count) in frequency_table {
        println!("{}: {}", level, count);
    }
}

fn main() -> io::Result<()> { // io::Result<()> allows us to propagate file-open and read errors cleanly using the ?
    let file = File::open("data.txt")?;
    let mut reader = BufReader::new(file); //reads file
    let mut buf = String::new(); //create string buffer
    let mut frequency_table: HashMap<String, usize> = HashMap::new();
    
    while reader.read_line(&mut buf)? > 0 { //0 indicates end of file
        let line = buf.trim_end();
        match parse_line(line) {
            Ok(entry) => {
                /*
                .entry returns an Entry enum object --> entry.level.to_owned() turns value from &str to String --> .or_insert() returns mutable reference or will insert with value inside parameter
                 */
                // *frequency_table.entry().or_insert(0)
                *frequency_table.entry(entry.level.to_owned()).or_insert(0) += 1;
                println!("\nTimestamp: {}", entry.timestamp);
                println!("Level: {}", entry.level);
                println!("Message: {}\n", entry.message);
            }
            Err(ParseError::MissingField) => println!("Missing field error!"),
            Err(ParseError::Blank) => println!("Blank value error!"),
        }
        buf.clear(); //clear buffer so next line doesn't append to it
    }

    display_frequency_table(&frequency_table);
    Ok(())
}

