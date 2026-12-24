# rfile

A small command-line file manager written in Rust, for learning filesystem operations with `std::fs`.

> **Status:** early stage. Errors are printed to standard output, and the exit code is always 0, even when a command fails.

## Features

- List a directory with permissions, type, name, size and modification time
- Show a directory as a tree, with an optional depth limit
- Show information about a single file or directory
- Create files and directories
- Rename or move files and directories
- Copy files, and copy directories recursively
- Read text files, and extract text from PDFs
- Move files and directories to the system trash
- Permanently delete files and empty directories

## Requirements

- Rust 1.85 or newer (2024 edition)
- Linux, macOS or another Unix-like system (file permissions use `std::os::unix`)
- `pdftotext`, only for the `read_pdf` command. It is part of Poppler: install `poppler-utils` on Fedora, Debian or Ubuntu, or `poppler` with Homebrew.

## Getting started

```bash
git clone https://github.com/atsed27/rust-file-cli.git
cd rust-file-cli
cargo build
cargo run -- list .
```

To use `rfile` as a command from any directory, install it:

```bash
cargo install --path .
rfile list .
```

## Usage

```text
rfile <command> <path> [new_path | depth]
```

| Command | Description |
| --- | --- |
| `list <path>` | List the entries in a directory |
| `tree <path> [depth]` | Show a directory and its subdirectories as a tree; `depth` limits how many levels are shown |
| `info <path>` | Show name, size, modification time and permissions |
| `read <path>` | Print a UTF-8 text file |
| `read_pdf <path>` | Print the text of a PDF |
| `create <path>` | Create an empty file; fails if it already exists |
| `mkdir <path>` | Create a directory; the parent must exist |
| `rename <path> <new_path>` | Rename or move; an existing file at `new_path` is overwritten |
| `copy <path> <new_path>` | Copy a file; an existing file at `new_path` is overwritten |
| `cpdir <path> <new_path>` | Copy a directory and everything in it; `new_path` is created if needed. Symlinks are copied as symlinks |
| `trash <path>` | Move a file or directory to the system trash |
| `delete <path>` | Permanently delete a file |
| `rmdir <path>` | Permanently delete an empty directory |

Every command needs a path, so use `rfile list .` for the current directory.

Run `rfile --help`, `rfile -h` or `rfile` with no arguments to see the list of commands.

`cpdir` copies the contents of `path` directly into `new_path`. If `new_path` already contains a subdirectory with the same name as one being copied, it stops with an error, and anything copied before that stays in place.

### Examples

```console
$ rfile mkdir notes
Directory created successfully: notes

$ rfile create notes/todo.txt
File created successfully: notes/todo.txt

$ rfile rename notes/todo.txt notes/done.txt
Renamed successfully: notes/todo.txt -> notes/done.txt

$ rfile copy notes/done.txt notes/backup.txt
Copied successfully: notes/backup.txt

$ rfile trash notes/done.txt
Moved to Trash successfully: notes/done.txt
```

`list` prints one entry per line, with times in UTC:

```console
$ rfile list .
Directory listing: .

rw-r--r--  [FILE]     Cargo.toml                      110 bytes  2026-12-23 13:05:11
rwxr-xr-x  [DIR]      src                              40 bytes  2026-12-23 13:08:08
```

`tree` sorts entries by name and marks directories with `/` and symlinks with `@`. It includes hidden files, and shows every level unless you give a depth:

```console
$ rfile tree src 1
src/
├── cli/
├── filesystem/
└── main.rs
```

## Running the tests

```bash
cargo test
```

The unit tests cover creating files and directories. They run in temporary directories, so they don't touch your own files.

## Project structure

```text
src/
├── main.rs             # Reads the command-line arguments
├── cli/
│   ├── mod.rs          # Module exports
│   ├── commands.rs     # Runs each command and prints the result
│   └── help.rs         # Prints the help text
└── filesystem/
    ├── mod.rs          # Module exports
    ├── operations.rs   # File and directory operations, and their unit tests
    ├── permissions.rs  # Formats mode bits as rwxr-xr-x
    └── types.rs        # FileInfo and FileType
```

## Dependencies

- [jiff](https://crates.io/crates/jiff) for formatting timestamps
- [junkyard](https://crates.io/crates/junkyard) for moving files to the system trash
- [tempfile](https://crates.io/crates/tempfile) for temporary directories in tests (development only)
