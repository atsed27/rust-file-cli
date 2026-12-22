use std::fs;
use std::path::Path;
fn list_directory(path: &Path) -> std::io::Result<()> {
    let entries = fs::read_dir(path)?;

    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();

        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            println!("[DIR] {}", name.to_string_lossy());
        } else if file_type.is_file() {
            println!("[FILE] {}", name.to_string_lossy());
        } else {
            println!("[OTHER] {}", name.to_string_lossy())
        }
    }

    Ok(())
}
fn main() {
    let path = Path::new(".");
    println!("path {:?}", path);

    match list_directory(path) {
        Ok(()) => println!("file path list"),
        Err(error) => println!("file path get error :{:?}", error),
    }
}
