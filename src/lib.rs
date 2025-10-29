use clap::Parser;

use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};

/// Rust head
#[derive(Parser, Debug)]
#[command(author, version, about)]
pub struct Args {
    /// target files
    #[arg(default_values_t = ["-".to_string()])]
    files: Vec<String>,

    /// print the first NUM lines instead of the first 10
    #[arg(
        short = 'n',
        long = "lines",
        conflicts_with = "bytes",
        default_value_t = 10,
        value_parser = parse_positive_int,
    )]
    lines: usize,

    /// print the first NUM bytes of each file
    #[arg(
        short = 'c',
        long = "bytes",
        value_parser = parse_positive_int,
    )]
    bytes: Option<usize>,
}

type MyResult<T> = Result<T, Box<dyn Error>>;


fn parse_positive_int(s: &str) -> Result<usize, String> {
    let value = s.parse::<usize>()
        .map_err(|_| format!("'{}' is not a valid number", s))?;

    if value == 0 {
        return Err("must be greater than 0".to_string());
    }

    Ok(value)
}

fn open(filename: &str) -> MyResult<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

fn head_print_lines<T: BufRead>(reader: &mut T, lines: usize) -> MyResult<()> {
    let mut line = String::new();
    for _ in 0..lines {
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }
        print!("{line}");
        line.clear();
    }
    Ok(())
}

fn head_print_bytes<T: BufRead>(reader: T, bytes: usize) -> MyResult<()> {
    let mut handle = reader.take(bytes as u64);
    let mut buffer = vec![0; bytes];
    let bytes_read = handle.read(&mut buffer)?;
    print!(
        "{}",
        String::from_utf8_lossy(&buffer[..bytes_read])
    );
    Ok(())
}

pub fn run(args: Args) -> MyResult<()> {
    let need_header = args.files.len() > 1;
    for (file_num, filename) in args.files.iter().enumerate() {
        match open(&filename) {
            Err(err) => eprintln!("{}: {}", filename, err),
            Ok(mut reader) => {
                if need_header {
                    println!(
                        "{}==> {} <==",
                        if file_num > 0 { "\n" } else { "" },
                        filename
                    );
                }
                if let Some(bytes) = args.bytes {
                    head_print_bytes(reader, bytes)?;
                } else {
                    head_print_lines(&mut reader, args.lines)?;
                }

                if need_header {println!();}
            },
        }
    }
    Ok(())
}