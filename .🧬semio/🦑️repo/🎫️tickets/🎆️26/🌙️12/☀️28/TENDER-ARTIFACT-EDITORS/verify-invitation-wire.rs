use std::{env,fs,path::PathBuf};
use semio_tendering::Tender;
#[cfg(gaeb)]
use profile::{decode_x83 as decode,encode_x83 as encode};
#[cfg(onorm)]
use profile::{decode,encode_request as encode};
#[cfg(sia)]
use profile::{decode_crbx as decode,encode_crbx as encode};

fn main() {
    let path=PathBuf::from(env::args_os().nth(1).unwrap());
    let json=fs::read(path.join("request.tendering")).unwrap();
    let expected=Tender::decode(&json).unwrap();
    assert!(expected.unpriced);
    let incoming=decode(&fs::read(path.join("browser")).unwrap()).unwrap();
    assert_eq!(incoming,expected);
    let output=encode(&incoming).unwrap();
    assert_eq!(decode(&output).unwrap(),expected);
    fs::write(path.join("native"),output).unwrap();
    #[cfg(sia)]
    for (name,price) in [("A",0.),("F",0.),("positive",1.25)] {
        let reply=decode(&fs::read(path.join(name)).unwrap()).unwrap();
        let mut priced=expected.clone();
        priced.unpriced=false;
        priced.items[0].price=price;
        assert_eq!(reply,priced);
    }
}
