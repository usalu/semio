use std::{fs,io::{self,BufRead}};
#[derive(Debug)] enum RegistryError { Unavailable }
use RegistryError::Unavailable;
fn checkpoint(cancelled:&dyn Fn()->bool)->Result<(),RegistryError>{ if cancelled(){Err(Unavailable)}else{Ok(())} }
#[path="../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🔐️authority/📋️sources/🔖️receipts/lexical.rs"] mod lexical;
fn main() -> io::Result<()> {
    let mut bounds=std::env::args().skip(1).map(|s|s.parse::<usize>().unwrap());
    let (minimum,per)=(bounds.next().unwrap(),bounds.next().unwrap());
    for line in io::stdin().lock().lines() {
        let path=line?;
        let source=fs::read_to_string(path)?;
        match lexical::imports(&source,minimum,per,&||false) {
            Ok(imports) => {
                for path in imports {
                    for byte in path.bytes() { print!("{byte:02x}"); }
                    print!(",");
                }
                println!();
            }
            Err(_) => println!("!bound"),
        }
    }
    Ok(())
}
