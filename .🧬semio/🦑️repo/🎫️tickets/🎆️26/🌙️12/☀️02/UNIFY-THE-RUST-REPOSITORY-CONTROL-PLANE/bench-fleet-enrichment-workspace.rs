//! 🔬 Compare workspace observations with and without a checked per-origin anchor.
use semio_framework_filesystem_workspace::Workspace;
use std::time::{Instant,SystemTime};
use std::path::Path;
fn read(w:&Workspace,path:&str)->Result<(Vec<u8>,Option<SystemTime>),String>{
 let mut out=Vec::new();let time=w.observe_modified_bytes(path,1_048_576,&||false,&mut |part|out.extend_from_slice(part)).map_err(|e|format!("{e:?}"))?;Ok((out,time))
}
fn full(w:&Workspace,origins:&[String],files:&[String])->Result<(Vec<(Vec<u8>,Option<SystemTime>)>,u128),String>{
 let t=Instant::now();let mut out=Vec::new();
 for origin in origins {for file in files {out.push(read(w,&format!("v1/origins/{origin}/{file}"))?);}}
 Ok((out,t.elapsed().as_micros()))
}
fn anchored(w:&Workspace,origins:&[String],files:&[String])->Result<(Vec<(Vec<u8>,Option<SystemTime>)>,u128,u128,u128),String>{
 let mut out=Vec::new();let(mut open,mut reads,mut check)=(0,0,0);
 for origin in origins {
  let name=format!("v1/origins/{origin}");let t=Instant::now();let dir=w.anchored_directory(&name,&||false).map_err(|e|format!("{e:?}"))?;let id=dir.root_identity().map_err(|e|format!("{e:?}"))?;open+=t.elapsed().as_micros();
  let t=Instant::now();for file in files {out.push(read(&dir,file)?);}reads+=t.elapsed().as_micros();
  let t=Instant::now();let named=w.entry_facts(&name,&||false).map_err(|e|format!("{e:?}"))?.ok_or("missing directory")?;if named.physical_identity()!=id||dir.root_identity().map_err(|e|format!("{e:?}"))?!=id{return Err("directory identity changed".into())};check+=t.elapsed().as_micros();
 }
 Ok((out,open,reads,check))
}
fn main(){
 let args:Vec<String>=std::env::args().collect();let root=Path::new(&args[1]);let w=Workspace::new(root).unwrap();let origins:Vec<String>=args[2].split(',').map(str::to_owned).collect();let files:Vec<String>=args[3].split(',').map(str::to_owned).collect();let rounds:usize=args[4].parse().unwrap();
 for i in 0..rounds {
  let pair=if i%2==0{let f=full(&w,&origins,&files);let a=anchored(&w,&origins,&files);(f,a)}else{let a=anchored(&w,&origins,&files);let f=full(&w,&origins,&files);(f,a)};
  match pair {(Ok((f,ft)),Ok((a,op,rd,ck))) if f==a=>println!("ok {ft} {op} {rd} {ck} {}",f.iter().map(|(b,_)|b.len()).sum::<usize>()),_=>println!("mismatch")}
 }
}
