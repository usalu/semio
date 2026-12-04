use std::{fs::OpenOptions, io::{BufRead, BufReader, Write}, sync::mpsc, thread, time::Duration};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut pipe = OpenOptions::new().read(true).write(true).open(&args[1]).unwrap();
    let mut reader = BufReader::new(pipe.try_clone().unwrap());
    if args[2] == "send-first" { pipe.write_all(b"request\n").unwrap(); }
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || { let mut line = String::new(); let result=reader.read_line(&mut line); tx.send((result.is_ok(),line)).unwrap(); });
    if args[2] == "read-first" { thread::sleep(Duration::from_millis(300)); pipe.write_all(b"request\n").unwrap(); }
    let (ok,line) = rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(ok && line == "verdict\n");
}
