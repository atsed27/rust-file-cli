use std::fs;
use std::path::Path;
fn list_directory(path: &Path) -> std::io::Result<()> {
    let entries = fs::read_dir(path)?;

    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();

        println!("{}", name.to_string_lossy());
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
