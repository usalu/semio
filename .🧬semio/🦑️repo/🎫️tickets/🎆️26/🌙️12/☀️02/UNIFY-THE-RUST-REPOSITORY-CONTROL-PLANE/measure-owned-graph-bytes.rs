//! ⏱️ Measures the Graph Store's two physical file admission paths against identical fixture bytes.

use semio_framework_filesystem_workspace::{IndexedRead,Workspace};
use std::io::{self,BufRead};
use std::time::Instant;

fn sample(root:&Workspace,device:u64,paths:&[&str],owned:bool)->(u64,u64,u128){
    let start=Instant::now();
    let (mut bytes,mut checksum)=(0u64,0u64);
    for path in paths {
        let mut consume=|chunk:&[u8]|{
            bytes+=chunk.len() as u64;
            checksum=chunk.iter().fold(checksum,|prior,value|prior.wrapping_mul(1099511628211)^u64::from(*value));
        };
        if owned {
            assert!(root.observe_owned_file_bytes(path,8192,Some(device),&||false,&mut consume).unwrap().is_some());
        } else {
            let facts= root.entry_facts(path,&||false).unwrap().unwrap();
            assert!(!facts.directory && facts.link_count()==1 && facts.physical_identity().0==device && facts.byte_length()<=8192);
            assert_eq!(root.observe_entry_bytes(path,8192,&facts,&||false,&mut consume).unwrap(),IndexedRead::Observed);
            assert_eq!(root.entry_facts(path,&||false).unwrap(),Some(facts));
        }
    }
    (bytes,checksum,start.elapsed().as_micros())
}

fn main(){
    let root=Workspace::new(std::env::args_os().nth(1).unwrap()).unwrap();
    let device=root.root_identity().unwrap().0;
    let names=io::stdin().lock().lines().map(Result::unwrap).collect::<Vec<_>>();
    let paths=names.iter().map(String::as_str).collect::<Vec<_>>();
    for turn in 0..8 {
        for owned in [turn%2!=0,turn%2==0] {
            let (bytes,checksum,micros)=sample(&root,device,&paths,owned);
            println!("{turn} {} {bytes} {checksum} {micros}",if owned{"owned"}else{"prior"});
        }
    }
}
