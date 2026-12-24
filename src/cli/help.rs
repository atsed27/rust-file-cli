pub fn print_help() {
    println!("RFile - A command-line file manager");
    println!();
    println!("Usage:");
    println!("  rfile <command> <path> [new_path | depth]");
    println!();
    println!("Commands:");
    println!("  list       List directory contents");
    println!("  create     Create a file");
    println!("  info       Display file information");
    println!("  read       Read a text file");
    println!("  read_pdf   Extract PDF text");
    println!("  mkdir      Create a directory");
    println!("  delete     Delete a file");
    println!("  trash      Move a file to Trash");
    println!("  rename     Rename a file or directory");
    println!("  rmdir      Remove an empty directory");
    println!("  tree       Display directory tree");
    println!("  copy       Copy a file");
    println!("  cpdir      Copy a directory recursively");
}
