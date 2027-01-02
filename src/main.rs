use std::env;
use std::fs;

fn main() {
    // Collect command line arguments
    let args: Vec<String> = env::args().collect();
    
    // TODO: error handling

    let query = &args[1];       // Target string
    let file_path = &args[2];   // Path to file

    println!("Searching for {query}");
    println!("In file {file_path}");

    // Read file contents
    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text:\n{contents}");
}
