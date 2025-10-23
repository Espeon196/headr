use clap::Parser;

use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

/// Rust head
#[derive(Parser, Debug)]
#[command(author, version, about)]
pub struct Args {
    /// target files
    #[arg(default_values_t = ["-".to_string()])]
    files: Vec<String>,

    /// print the first NUM lines instead of the first 10
    #[arg(short = 'n', long = "lines", conflicts_with = "bytes", default_value_t = 10)]
    lines: usize,

    /// print the first NUM bytes of each file
    #[arg(short = 'c', long = "bytes")]
    bytes: Option<usize>,
}

type MyResult<T> = Result<T, Box<dyn Error>>;


pub fn run(args: Args) -> MyResult<()> {
    dbg!(args);
    Ok(())
}