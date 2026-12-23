#[derive(Debug)]
pub enum FileType {
    File,
    Directory,
    Symlink,
    Other,
}

#[derive(Debug)]
pub struct FileInfo {
    pub name: String,
    pub file_type: FileType,
    pub size: u64,
    pub modified_date: String,
    pub permissons: String,
}
