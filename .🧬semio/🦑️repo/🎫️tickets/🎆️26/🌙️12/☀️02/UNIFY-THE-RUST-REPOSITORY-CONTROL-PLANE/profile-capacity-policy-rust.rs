use std::{fs,time::Instant};
fn main(){let s=fs::read(std::env::args_os().nth(1).unwrap()).unwrap();for i in 0..3{let at=Instant::now();let result=semio_framework_capacity_run_request::Policy::from_host_policy(&s);println!("{} {} {}",i,at.elapsed().as_micros(),result.is_ok());}}
