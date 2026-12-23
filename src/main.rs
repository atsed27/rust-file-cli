use std::path::Path;
mod filesystem;
use filesystem::{FileType, create_dirctory, create_file, list_directory, reading_file};

use crate::filesystem::{dir_remove, file_remove, file_rename, get_file_info};
// use filesystem::operations::list_directory;
// use filesystem::types::FileType;
fn main() {
    let path = Path::new("./");
    println!("Directory listing: {}\n", path.display());

    match list_directory(path) {
        Ok(files) => {
            for file in files {
                match file.file_type {
                    FileType::Directory => {
                        println!(
                            "{}  {:<9}  {:<24} {:>10} bytes  {}",
                            file.permissons, "[DIR]", file.name, file.size, file.modified_date
                        );
                    }
                    FileType::File => {
                        println!(
                            "{}  {:<9}  {:<24} {:>10} bytes  {}",
                            file.permissons, "[FILE]", file.name, file.size, file.modified_date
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

    //let cerate dirctory
    let new_dir = Path::new("./dani");
    match create_dirctory(new_dir) {
        Ok(()) => println!("\nDirectory created successfully."),
        Err(error) => println!("\nError: failed to create directory: {error}"),
    }
    //create new file
    let new_file = Path::new("./dani/daniel.txt");
    match create_file(new_file) {
        Ok(()) => println!("File created successfully."),
        Err(error) => println!("Error: failed to create file: {error}"),
    }

    //let rename file
    let original = Path::new("./dani/daniel.txt");
    let renamed_to = Path::new("./dani/lap.txt");
    match file_rename(original, renamed_to) {
        Ok(()) => println!("File renamed successfully."),
        Err(err) => println!("Error: failed to rename file: {err}"),
    }

    //let remove file
    let file_delete = Path::new("./dani/lap.txt");
    match file_remove(file_delete) {
        Ok(()) => println!("File deleted successfully."),
        Err(err) => println!("Error: failed to delete file: {err}"),
    }

    //let remove dir
    let delete_dir = Path::new("./daniel");
    match dir_remove(delete_dir) {
        Ok(()) => println!("Directory removed successfully."),
        Err(err) => println!("Error: failed to remove directory: {err}"),
    }

    //reading file contet man
    let file_read = Path::new("./daniel/lap.txt");

    match reading_file(file_read) {
        Ok(content) => println!("\nFile content:\n{content}"),
        Err(err) => println!("\nError: failed to read file: {err}"),
    }

    //get file info man
    let file_info = Path::new("./daniel/lap.txt");
    match get_file_info(file_info) {
        Ok(data) => println!(
            "\nFile information:\n  Name:        {}\n  Size:        {} bytes\n  Modified:    {} UTC\n  Permissions: {}",
            data.name, data.size, data.modified_date, data.permissons
        ),
        Err(err) => println!("\nError: failed to get file information: {err}"),
    }
}
