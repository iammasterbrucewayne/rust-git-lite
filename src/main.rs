use flate2::read::ZlibDecoder;
use std::env;
use std::fs;
use std::io::{self, Read};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Not enough arguments provided");
        return;
    }

    match args[1].as_str() {
        "init" => {
            fs::create_dir(".git").unwrap();
            fs::create_dir(".git/objects").unwrap();
            fs::create_dir(".git/refs").unwrap();
            fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
            println!("Initialized git directory");
        }
        "cat-file" if args.len() == 4 && args[2] == "-p" => {
            let blob_sha = &args[3];
            let path = format!(".git/objects/{}/{}", &blob_sha[..2], &blob_sha[2..]);
            let mut file = fs::File::open(&path).unwrap();
            let mut contents = Vec::new();
            file.read_to_end(&mut contents).unwrap();

            let mut decoder = ZlibDecoder::new(&contents[4..]); // Skip the header
            let mut result = String::new();
            decoder.read_to_string(&mut result).unwrap();
            print!("{}", result);
        }
        _ => {
            eprintln!("unknown command: {}", args[1]);
        }
    }
}
