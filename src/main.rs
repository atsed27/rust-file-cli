use std::path::Path;
mod filesystem;
use filesystem::{FileType, create_dirctory, create_file, list_directory};

use crate::filesystem::{dir_remove, file_remove, file_rename};
// use filesystem::operations::list_directory;
// use filesystem::types::FileType;
fn main() {
    let path = Path::new("./");
    println!("path {:?}", path);

    match list_directory(path) {
        Ok(files) => {
            for file in files {
                match file.file_type {
                    FileType::Directory => {
                        println!(
                            "{}  [DIR] {} {} bytes {}",
                            file.permissons, file.name, file.size, file.modified_date
                        );
                    }
                    FileType::File => {
                        println!(
                            "{} [FILE] {} {} bytes {}",
                            file.permissons, file.name, file.size, file.modified_date
                        );
                    }
                    FileType::Symlink => {
                        println!("{}  [SYMLINK] {}", file.permissons, file.name);
                    }
                    FileType::Other => {
                        println!("{} [OTHER] {}", file.permissons, file.name);
                    }
                }
            }
        }
        Err(error) => println!("file path get error :{:?}", error),
    }

    //let cerate dirctory
    let new_dir = Path::new("./dani");
    match create_dirctory(new_dir) {
        Ok(()) => println!("file dirc new is create man"),
        Err(error) => println!("dirctoyr can create {:?}", error),
    }
    //create new file
    let new_file = Path::new("./dani/daniel.txt");
    match create_file(new_file) {
        Ok(()) => println!("file is create succesfully man"),
        Err(error) => println!("file create get error {:?}", error),
    }

    //let rename file
    let original = Path::new("./dani/daniel.txt");
    let renamed_to = Path::new("./dani/lap.txt");
    match file_rename(original, renamed_to) {
        Ok(()) => println!("file is reame succesfuly"),
        Err(err) => println!("file is not rename {:?}", err),
    }

    //let remove file
    let file_delete = Path::new("./dani/lap.txt");
    match file_remove(file_delete) {
        Ok(()) => println!("file is deleted"),
        Err(err) => println!("file is can't delete staff {:?}", err),
    }

    //let remove dir
    let delete_dir = Path::new("./daniel");
    match dir_remove(delete_dir) {
        Ok(()) => println!("remove dir"),
        Err(err) => println!("dirctory canr remove {:?}", err),
    }
}
