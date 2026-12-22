use std::fs;
use std::path::Path;
#[derive(Debug)]
struct FileInfo {
    name: String,
    is_directory: bool,
    size: u64,
    modified_date: String,
}
fn list_directory(path: &Path) -> std::io::Result<Vec<FileInfo>> {
    let entries = fs::read_dir(path)?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();

        let file_type = entry.file_type()?;
        let meta_data = entry.metadata()?;
        let size = meta_data.len();
        let modified = meta_data.modified()?;
        let timestamp =
            jiff::Timestamp::try_from(modified).map_err(|error| std::io::Error::other(error))?;
        let formatted = timestamp.strftime("%Y-%m-%d %H:%M:%S").to_string();
        // let duration = match modified.duration_since(std::time::UNIX_EPOCH) {
        //     Ok(duration) => duration.as_secs(),
        //     Err(error) => {
        //         eprint!("Time error {}", error);
        //         0
        //     }
        // };

        let file_info = FileInfo {
            name: name.to_string_lossy().into_owned(),
            is_directory: file_type.is_dir(),
            size,
            modified_date: formatted,
        };

        files.push(file_info);
    }

    Ok(files)
}
fn main() {
    let path = Path::new(".");
    println!("path {:?}", path);

    match list_directory(path) {
        Ok(files) => {
            for file in files {
                if file.is_directory {
                    println!(
                        "[DIR {}    {} byte   duration {} ",
                        file.name, file.size, file.modified_date
                    );
                } else {
                    println!(
                        "[File] {}  {} byte  duration {}",
                        file.name, file.size, file.modified_date
                    );
                }
            }
        }
        Err(error) => println!("file path get error :{:?}", error),
    }
}
