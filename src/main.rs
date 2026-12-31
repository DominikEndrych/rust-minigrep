use std::env;

fn main() {
    // Collect command line arguments
    let args: Vec<String> = env::args().collect();
    
    let query = &args[1];       // Target string
    let file_path = &args[2];   // Path to file

    println!("Searching for {query}");
    println!("In file {file_path}");
}
