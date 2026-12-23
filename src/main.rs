use std::env;
use std::path::Path;

mod cli;
mod filesystem;

use crate::cli::execute_command;
fn main() {
    let mut args = env::args();

    let _program = args.next();
    let command = match args.next() {
        Some(value) => value,
        None => {
            println!("No command provided");
            return;
        }
    };
    let path = match args.next() {
        Some(value) => value,
        None => {
            println!("Please provide a path.");
            return;
        }
    };

    let path = Path::new(&path);

    let new_path = if command != "tree" { args.next() } else { None };

    let max_depth = if command == "tree" {
        match args.next() {
            Some(value) => match value.parse::<usize>() {
                Ok(depth) => depth,
                Err(_) => {
                    println!("Invalid depth. Please provide a valid number.");
                    return;
                }
            },
            None => usize::MAX,
        }
    } else {
        usize::MAX
    };

    let new_path = new_path.as_deref().map(Path::new);

    execute_command(&command, path, new_path, max_depth);
}
