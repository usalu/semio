use std::{fs,time::Instant};
fn main(){for path in std::env::args_os().skip(1){let at=Instant::now();let bytes=fs::read(&path).unwrap();let read=at.elapsed().as_micros();let at=Instant::now();let _:serde_json::Value=serde_json::from_slice(&bytes).unwrap();let parse=at.elapsed().as_micros();println!("{} {} {} {}",path.to_string_lossy(),bytes.len(),read,parse);}}
