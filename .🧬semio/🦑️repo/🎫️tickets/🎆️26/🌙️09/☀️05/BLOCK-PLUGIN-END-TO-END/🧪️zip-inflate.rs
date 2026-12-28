#![allow(dead_code)]

#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io/🧮️zlib/🔢️adler-bit-io-and-huffman/🦀️.rs"]
mod bit_io;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io/🧮️zlib/🔎️lz77-matching/🦀️.rs"]
mod lz77;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/🚪️io/🧮️zlib/🔓️inflate-and-zlib-frame/🦀️.rs"]
mod inflate_and_zlib_frame;

use bit_io::*;
use lz77::*;
use std::io::Write;

struct TunedDeflateEncodeJob;

impl TunedDeflateEncodeJob {
    fn level_nine(_: Vec<u8>) -> Self { unreachable!("decoder-only fixture") }
    fn illustrator(_: Vec<u8>) -> Self { unreachable!("decoder-only fixture") }
    fn finish(self) -> Vec<u8> { unreachable!("decoder-only fixture") }
}

fn deflate_raw(_: &[u8]) -> Vec<u8> { unreachable!("decoder-only fixture") }

fn main() {
    let mut args = std::env::args_os().skip(1);
    let source = std::fs::read(args.next().unwrap()).unwrap();
    let budget = args.next().unwrap().into_string().unwrap().parse().unwrap();
    let output = if let Some(after) = args.next() {
        let after = after.into_string().unwrap().parse::<usize>().unwrap();
        inflate_and_zlib_frame::inflate_raw_checked(&source, budget, &mut |expanded| {
            if expanded >= after {
                eprintln!("Stopped at {expanded} bytes");
                false
            } else {
                true
            }
        })
    } else {
        inflate_and_zlib_frame::inflate_raw_bounded(&source, budget)
    };
    match output {
        Ok(decoded) => std::io::stdout().write_all(&decoded).unwrap(),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}
