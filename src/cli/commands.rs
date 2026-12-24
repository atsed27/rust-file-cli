use std::path::Path;

use crate::filesystem::{
    FileType, copy_file, create_dirctory, create_file, dir_remove, file_remove, file_rename,
    get_file_info, list_directory, move_to_trash, operations::copy_dir, print_tree, reading_file,
    reading_pdf,
};

pub fn execute_command(command: &str, path: &Path, new_path: Option<&Path>, max_depth: usize) {
    match command {
        "list" => {
            println!("Directory listing: {}\n", path.display());

            match list_directory(path) {
                Ok(files) => {
                    for file in files {
                        match file.file_type {
                            FileType::Directory => {
                                println!(
                                    "{}  {:<9}  {:<24} {:>10} bytes  {}",
                                    file.permissons,
                                    "[DIR]",
                                    file.name,
                                    file.size,
                                    file.modified_date
                                );
                            }
                            FileType::File => {
                                println!(
                                    "{}  {:<9}  {:<24} {:>10} bytes  {}",
                                    file.permissons,
                                    "[FILE]",
                                    file.name,
                                    file.size,
                                    file.modified_date
                                );
                            }
                            FileType::Symlink => {
                                println!("{}  {:<9}  {}", file.permissons, "[SYMLINK]", file.name);
                            }
                            FileType::Other => {
                                println!("{}  {:<9}  {}", file.permissons, "[OTHER]", file.name);
                            }
                        }
                    }
                }
                Err(error) => println!("Error: failed to list directory: {error}"),
            }
        }
        "create" => match create_file(path) {
            Ok(()) => println!("File created successfully: {}", path.display()),
            Err(error) => println!("Error: failed to create file: {error}"),
        },

        "info" => match get_file_info(path) {
            Ok(data) => println!(
                "\nFile information:\n  Name:        {}\n  Size:        {} bytes\n  Modified:    {}\n  Permissions: {}",
                data.name, data.size, data.modified_date, data.permissons
            ),
            Err(err) => println!("Error: failed to get file information: {err}"),
        },
        "read" => match reading_file(path) {
            Ok(content) => println!("{content}"),
            Err(error) => println!("Error: failed to read file: {error}"),
        },
        "read_pdf" => match reading_pdf(path) {
            Ok(content) => println!("{content}"),
            Err(error) => println!("Error: failed to read PDF: {error}"),
        },
        "mkdir" => match create_dirctory(path) {
            Ok(()) => println!("Directory created successfully: {}", path.display()),
            Err(error) => println!("Error: failed to create directory: {error}"),
        },
        "delete" => match file_remove(path) {
            Ok(()) => println!("File deleted successfully: {}", path.display()),
            Err(error) => println!("Error: failed to delete file: {error}"),
        },
        "trash" => match move_to_trash(path) {
            Ok(()) => println!("Moved to Trash successfully: {}", path.display()),
            Err(error) => println!("Error: failed to move to Trash: {error}"),
        },
        "rename" => match new_path {
            Some(new_path) => match file_rename(path, new_path) {
                Ok(()) => println!(
                    "Renamed successfully: {} -> {}",
                    path.display(),
                    new_path.display()
                ),
                Err(error) => println!("Error: failed to rename: {error}"),
            },
            None => {
                println!("Missing destination path for rename.");
                println!("Usage: rfile rename <source> <destination>");
            }
        },
        "rmdir" => match dir_remove(path) {
            Ok(()) => println!("Directory removed successfully: {}", path.display()),
            Err(error) => println!("Error: failed to remove directory: {error}"),
        },
        "tree" => match print_tree(path, "", 0, max_depth) {
            Ok(()) => {}
            Err(error) => println!("Error: failed to display tree: {error}"),
        },
        "copy" => match new_path {
            Some(destination) => match copy_file(path, destination) {
                Ok(()) => println!("Copied successfully: {}", destination.display()),
                Err(error) => println!("Error: failed to copy: {error}"),
            },
            None => {
                println!("Missing destination path for copy.");
                println!("Usage: rfile copy <source> <destination>");
            }
        },
        "cpdir" => match new_path {
            Some(destination) => match copy_dir(path, destination) {
                Ok(()) => println!("Copied successfully :{}", destination.display()),
                Err(error) => println!("Error: failed to copy: {error}"),
            },
            None => {
                println!("Missing destination path for cpdir.");
                println!("Usage: rfile cpdir <source> <destination>");
            }
        },

        _ => println!("Unknown command: {command}"),
    }
}
