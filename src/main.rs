use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

use clap::Parser;
use flate2::read::ZlibDecoder;

#[derive(Debug, Parser)]
#[command(about = "A minimal git cli implemented in Rust")]
enum Command {
    #[command(about = "Create an empty Git repository or reinitialize an existing one")]
    Init,
    #[command(about = "Provide content or type and size information for repository objects")]
    CatFile {
        sha: String
    },
}

fn main() {
    let cmd = Command::parse();

    match cmd {
        Command::Init => init(),
        Command::CatFile { sha } => cat_file(&sha),
    }
}

fn init() {
    fs::create_dir_all(".git/objects").unwrap();
    fs::create_dir_all(".git/refs").unwrap();
    fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
}

fn cat_file(sha: &str) {
    let object_path = format!(".git/objects/{}/{}", &sha[..2], &sha[2..]);
    let path = Path::new(&object_path);

    let file = fs::File::open(path).expect("Failed to open blob object file");
    let mut decoder = ZlibDecoder::new(file);
    let mut decompressed_data = Vec::new();

    decoder.read_to_end(&mut decompressed_data).expect("Failed to decompress data");
    
    let content_start_idx = find_blob_content_start(&decompressed_data);
    let content = String::from_utf8_lossy(&decompressed_data[content_start_idx..]);
    print!("{}", content);
}

fn find_blob_content_start(decompressed_data: &[u8]) -> usize {
    const PREFIX_SIZE: usize = 11; // "blob <size>\0" is 11 bytes
    // Check against the expected prefix, otherwise return safe default
    if decompressed_data.starts_with(b"blob ") {
        return PREFIX_SIZE; // Return starting index for blob content
    }
    0 // In case of unexpected data, start from the beginning (should not happen)
}
