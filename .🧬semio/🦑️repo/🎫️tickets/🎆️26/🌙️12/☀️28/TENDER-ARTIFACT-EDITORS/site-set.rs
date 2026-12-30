use semio_tender_sia::decode_set;
use std::{env,fs,path::PathBuf};
fn main() {
    let path=PathBuf::from(env::args_os().nth(1).unwrap());
    let read=|name:&str|decode_set(&fs::read(path.join(name)).unwrap()).unwrap();
    assert_eq!(read("edited.sia.zip"), read("site.sia.zip"));
    println!("Desktop revision and offline browser download match.");
}
