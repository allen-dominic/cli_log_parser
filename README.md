# CLI Log Parser

## Building and running cargo package
- `cargo check` quickly checks code to make sure it compiles but doesn't product executable
- Build --> `cargo build` --> creates an executable file in target/debug
- Use `cargo run` to compile, then run the executable file
- Run executable file --> `./target/debug/<projectName>`

### Purpose
- Learn how the borrowing system for Rust differentiates from C++.
- Gain some familiarity with importing other rust files, rust string parsing, enums, and structs.
- Parse through file logs and count frequency of log levels.

### Requirements
- Read through file and parse lines by timestamp, level, and message
- Track frequency of different levels
- Accept file path and filter flags from cli with `clap`

### Constraints
- The program accepts no more than three arguments. If arguments succeed three, the program will read the next argument as a part of the line.
