pub enum ParseError { //Parse Error for Result Err
    Blank,
    MissingField,
}

//holds the different log values
pub struct LogEntry<'a> {
    pub timestamp: &'a str,
    pub level: &'a str,
    pub message: &'a str,
}

pub fn parse_line<'a>(line: &'a str) -> Result<LogEntry<'a>, ParseError> {
    let line = line.trim();
    if line.is_empty() {
        return Err(ParseError::Blank);
    }

    let (timestamp, rest) = line.split_once(char::is_whitespace).ok_or(ParseError::MissingField)?; //splits line into a tuple with two halves --> time stamp, and the rest of the string (level and message)

    let (level, message) = rest
        .trim_start() //removes leading whitespace
        .split_once(char::is_whitespace) //split at the next whitespace of any kind
        .ok_or(ParseError::MissingField)?; //turn Option into Result meaning Some() becomes Ok() and None becomes Err() with ParseError::MissingField

    Ok(LogEntry { //return LogEntry
        timestamp,
        level,
        message: message.trim_start(),
    })
}