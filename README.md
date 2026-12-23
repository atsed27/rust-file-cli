# rfile

A small file manager written in Rust, for learning filesystem operations with `std::fs`.

> **Status:** early stage. `rfile` does not take command-line arguments yet. `main.rs` runs a fixed demo of each operation.

## Features

- List a directory with permissions, type, name, size and modification time
- Create files and directories
- Rename files
- Remove files and empty directories
- Read a text file
- Get information about a single file

## Requirements

- Rust 1.85 or newer (2024 edition)
- Linux, macOS or another Unix-like system (file permissions use `std::os::unix`)

## Getting started

```bash
git clone https://github.com/atsed27/rust-file-cli.git
cd rust-file-cli
cargo run
```

Run it from the project root, because the demo uses relative paths. It will:

1. List the current directory
2. Create `./dani` and `./dani/daniel.txt`
3. Rename that file to `./dani/lap.txt`, then delete it
4. Try to remove `./daniel`, which fails while the directory contains files
5. Print the content and details of `./daniel/lap.txt`

The demo leaves `./dani` behind, so later runs report that the directory already exists and then continue.

Directory entries are printed in this format, with times in UTC:

```text
rw-r--r-- [FILE] Cargo.toml 98 bytes 2026-01-15 10:30:00
rwxr-xr-x  [DIR] src 4096 bytes 2026-01-15 10:30:00
```

## Project structure

```text
src/
├── main.rs             # Demo of all operations
└── filesystem/
    ├── mod.rs          # Module exports
    ├── operations.rs   # File and directory operations
    ├── permissions.rs  # Formats mode bits as rwxr-xr-x
    └── types.rs        # FileInfo and FileType
```

## Operations

All functions take `&Path` arguments and return `std::io::Result`.

| Function | Description |
| --- | --- |
| `list_directory(path)` | Returns a `Vec<FileInfo>` for the entries in a directory |
| `get_file_info(path)` | Returns `FileInfo` for one path (follows symlinks) |
| `reading_file(path)` | Returns the content of a UTF-8 text file |
| `create_file(path)` | Creates an empty file; fails if it already exists |
| `create_dirctory(path)` | Creates a directory; the parent must exist |
| `file_rename(old_path, new_path)` | Renames or moves a file |
| `file_remove(path)` | Deletes a file |
| `dir_remove(path)` | Deletes an empty directory |

## Dependencies

- [jiff](https://crates.io/crates/jiff) for formatting timestamps
