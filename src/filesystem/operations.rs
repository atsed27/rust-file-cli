use super::permissions;
use super::{FileInfo, FileType};

use ::std::fs::OpenOptions;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

pub fn list_directory(path: &Path) -> std::io::Result<Vec<FileInfo>> {
    let entries = fs::read_dir(path)?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();

        let entry_type = entry.file_type()?;
        //get file type by match
        let file_type = match (
            entry_type.is_file(),
            entry_type.is_dir(),
            entry_type.is_symlink(),
        ) {
            (true, false, false) => FileType::File,
            (false, true, false) => FileType::Directory,
            (false, false, true) => FileType::Symlink,
            _ => FileType::Other,
        };

        let meta_data = entry.metadata()?;
        let size = meta_data.len();
        let modified = meta_data.modified()?;
        let mode = meta_data.permissions().mode();
        let permission = mode & 0o777;
        let permission_format = permissions::format_permissions(permission);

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
            file_type: file_type,
            size,
            modified_date: formatted,
            permissons: permission_format,
        };

        files.push(file_info);
    }

    Ok(files)
}

pub fn create_file(path: &Path) -> std::io::Result<()> {
    OpenOptions::new().write(true).create_new(true).open(path)?;

    Ok(())
}

pub fn create_dirctory(path: &Path) -> std::io::Result<()> {
    fs::create_dir(path)?;

    Ok(())
}

pub fn file_rename(old_path: &Path, new_path: &Path) -> std::io::Result<()> {
    fs::rename(old_path, new_path)?;
    Ok(())
}

pub fn file_remove(path: &Path) -> std::io::Result<()> {
    fs::remove_file(path)?;
    Ok(())
}

pub fn dir_remove(path: &Path) -> std::io::Result<()> {
    fs::remove_dir(path)?;
    Ok(())
}
pub fn move_to_trash(path: &Path) -> std::io::Result<()> {
    junkyard::discard(path)
        .map(|_| ())
        .map_err(std::io::Error::other)
}

pub fn reading_file(path: &Path) -> std::io::Result<String> {
    let content = fs::read_to_string(path)?;
    Ok(content)
}
pub fn reading_pdf(path: &Path) -> std::io::Result<String> {
    let output = Command::new("pdftotext").arg(path).arg("-").output()?;

    if !output.status.success() {
        return Err(std::io::Error::other(
            String::from_utf8_lossy(&output.stderr).to_string(),
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn get_file_info(path: &Path) -> std::io::Result<FileInfo> {
    let name = path
        .file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned();
    let file_metadata = fs::metadata(path)?;

    let entry_type = file_metadata.file_type();

    let file_type = if entry_type.is_file() {
        FileType::File
    } else if entry_type.is_dir() {
        FileType::Directory
    } else if entry_type.is_symlink() {
        FileType::Symlink
    } else {
        FileType::Other
    };

    let size = file_metadata.len();
    let modified = file_metadata.modified()?;
    let timestamp =
        jiff::Timestamp::try_from(modified).map_err(|error| std::io::Error::other(error))?;
    let formatted = timestamp.strftime("%Y-%m-%d %H:%M:%S").to_string();

    let mode = file_metadata.permissions().mode();
    let permission = mode & 0o777;
    let permission_format = permissions::format_permissions(permission);

    let file_info = FileInfo {
        name: name,
        file_type: file_type,
        size,
        modified_date: formatted,
        permissons: permission_format,
    };
    Ok(file_info)
}

pub fn print_tree(
    path: &Path,
    prefix: &str,
    current_depth: usize,
    max_depth: usize,
) -> std::io::Result<()> {
    // Print the root directory only once.
    if current_depth == 0 {
        println!("{}/", path.display());
    }

    // Stop when we reach the maximum depth.
    if current_depth >= max_depth {
        return Ok(());
    }

    let mut entries: Vec<_> = fs::read_dir(path)?.collect::<Result<_, _>>()?;

    // Sort entries alphabetically.
    entries.sort_by_key(|entry| entry.file_name());

    for (index, entry) in entries.iter().enumerate() {
        let is_last = index == entries.len() - 1;

        let file_type = entry.file_type()?;
        let name = entry.file_name();
        let name = name.to_string_lossy();

        let branch = if is_last { "└── " } else { "├── " };

        let display_name = if file_type.is_dir() {
            format!("{name}/")
        } else if file_type.is_symlink() {
            format!("{name}@")
        } else {
            name.to_string()
        };

        println!("{prefix}{branch}{display_name}");

        // Recurse only into directories within the depth limit.
        if file_type.is_dir() && current_depth + 1 < max_depth {
            let child_prefix = if is_last {
                format!("{prefix}    ")
            } else {
                format!("{prefix}│   ")
            };

            print_tree(&entry.path(), &child_prefix, current_depth + 1, max_depth)?;
        }
    }

    Ok(())
}

pub fn copy_file(source: &Path, destnetion: &Path) -> std::io::Result<()> {
    fs::copy(source, destnetion)?;
    Ok(())
}

pub fn copy_dir(source: &Path, destination: &Path) -> std::io::Result<()> {
    //if dir is not found create destintion dir
    fs::create_dir_all(destination)?;
    let entries = fs::read_dir(source)?;
    for entry in entries {
        let entry = entry?;
        let entry_type = entry.file_type()?;
        //println!("eache entry is {:?} {:?}", entry, entry_type);
        let source_path = entry.path();
        let name = entry.file_name();
        if entry_type.is_file() {
            //println!("path is {:?} {:?}", source_path, destination);
            let destination_path = destination.join(name);
            fs::copy(source_path, &destination_path)?;
        } else if entry_type.is_dir() {
            let destination_path = destination.join(&name);
            //println!("des {:?} and sourpa {:?}", destination_path, source_path);
            fs::create_dir(&destination_path)?;
            copy_dir(&source_path, &destination_path)?;
        } else if entry_type.is_symlink() {
            let target = fs::read_link(&source_path)?;
            let destination_path = destination.join(name);
            // println!("lap{:?} {:?}", target, source_path);
            std::os::unix::fs::symlink(target, destination_path)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_create_file() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        let result = create_file(&file_path);

        assert!(result.is_ok());
        assert!(file_path.exists());
    }
    #[test]
    fn test_create_existing_file() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        create_file(&file_path).unwrap();

        let result = create_file(&file_path);

        assert!(result.is_err());
    }

    #[test]
    fn test_create_directory() {
        let temp_dir = tempdir().unwrap();
        let dir_path = temp_dir.path().join("test_directory");

        let result = create_dirctory(&dir_path);

        assert!(result.is_ok());
        assert!(dir_path.is_dir());
    }
}
