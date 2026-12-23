use std::path::Path;
mod filesystem;
use filesystem::{FileType, create_file, list_directory};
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

    //create new file
    let new_file = Path::new("./daniel.txt");
    match create_file(new_file) {
        Ok(()) => println!("file is create succesfully man"),
        Err(error) => println!("file create get error {:?}", error),
    }
}
