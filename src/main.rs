use std::env;
use std::path::Path;

mod cli;
mod filesystem;

use crate::cli::{execute_command, print_help};

fn main() {
    let mut args = env::args();

    let _program = args.next();
    let command = match args.next() {
        Some(value) => value,
        None => {
            print_help();
            return;
        }
    };
    if command == "--help" || command == "-h" {
        print_help();
        return;
    }
    let path = match args.next() {
        Some(value) => value,
        None => {
            println!("Missing path for command: {command}");
            match command.as_str() {
                "rename" | "copy" | "cpdir" => {
                    println!("Usage: rfile {command} <source> <destination>");
                }
                "tree" => println!("Usage: rfile tree <path> [depth]"),
                _ => println!("Usage: rfile {command} <path>"),
            }
            return;
        }
    };

    let path = Path::new(&path);
    let new_path = match command.as_str() {
        "rename" | "copy" | "cpdir" => args.next(),
        _ => None,
    };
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
    if args.next().is_some() {
        println!("Unexpected extra argument provided.");
        println!("Use 'rfile --help' to see available commands.");
        return;
    }

    execute_command(&command, path, new_path, max_depth);
}
