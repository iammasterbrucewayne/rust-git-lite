use std::env;
use std::fs;

fn main() {
    eprintln!("Logs from your program will appear here!");

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Not enough arguments provided");
        return;
    }

    match args[1].as_str() {
        "init" => {
            fs::create_dir(".git").unwrap();  // Ensure .git directory is created
            fs::create_dir(".git/objects").unwrap();  // Ensure .git/objects directory is created
            fs::create_dir(".git/refs").unwrap();  // Ensure .git/refs directory is created
            fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();  // Write the HEAD file
            println!("Initialized git directory");
        }
        _ => {
            eprintln!("unknown command: {}", args[1]);  // Handle unknown commands
        }
    }
}
