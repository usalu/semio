#![allow(dead_code)]
extern crate self as semio_framework_hash;
extern crate self as db_io_core;
pub const DB_IO_BACKEND_CONTROLS:usize=64;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct DbIoBackendControl {slot:u16,generation:u64}
pub fn db_io_backend_parts(control:DbIoBackendControl)->(u16,u64){(control.slot,control.generation)}
pub fn request_controller(_:DbIoBackendControl){}
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🔏️hash/🦀️.rs"]
mod hash;
pub use hash::{hash, Hasher};

mod storage {
    pub const DB_IO_PAGE_BYTES: usize = 16384;
    pub const DB_IO_LEDGER_ITEMS: usize = 8;
    pub mod fs {
        use crate::DbIoBackendControl;
        use std::{io::{Read,Seek,SeekFrom,Write},path::{Path,PathBuf},sync::Mutex};
        #[derive(Clone,Copy)] pub struct ContentHash(pub [u8;32]);
        impl std::fmt::Display for ContentHash { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { for byte in self.0 { write!(f,"{byte:02x}")?; } Ok(()) } }
        #[derive(Debug)] pub enum DbError { InvalidArgument(String), Unavailable(String), Corrupt(String), Internal(String), Closed }
        fn io_err(error:std::io::Error)->DbError { DbError::Internal(error.to_string()) }
        fn payload_path(root:&Path, hash:&ContentHash)->PathBuf { let hex=hash.to_string();root.join("payload").join(&hex[..2]).join(format!("{hex}.bin")) }
        #[path = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/📁️fs/💽️fs-storage/📦️payload-stage.rs"]
        mod stage;
        pub fn run(root:&Path) {
            let bytes=b"hello"; let address=ContentHash(*semio_framework_hash::hash(bytes).as_bytes());
            let mut sessions=stage::PayloadSessions::new(); sessions.bind(DbIoBackendControl{slot:0,generation:1});
            let mut key=sessions.begin(root,address,5).unwrap();
            sessions.append(&key,0,bytes).unwrap();
            assert_eq!(sessions.commit_step(&key).unwrap(),stage::StageCommit::Complete);
            sessions.release(&mut key).unwrap();
            let next=sessions.begin(root,address,5).unwrap();
            assert!(sessions.append(&key,0,bytes).is_err());
            drop(next);assert!(sessions.release_requested_step().unwrap());assert!(sessions.terminal_is_empty());
            let mut reader=stage::PayloadRangeRead::open(root,address).unwrap(); let mut output=[0;3];
            reader.read(1,&mut output).unwrap(); assert_eq!(&output,b"ell");
            drop(reader);
        }
    }
}
fn main(){let root=std::env::args_os().nth(1).expect("scratch directory");let root=std::path::Path::new(&root);std::fs::create_dir_all(root).unwrap();storage::fs::run(root);std::fs::remove_dir_all(root).unwrap();println!("filesystem payload stage harness passed");}
