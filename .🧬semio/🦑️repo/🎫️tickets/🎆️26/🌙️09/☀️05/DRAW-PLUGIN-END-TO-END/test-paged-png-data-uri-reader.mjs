import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {strict as assert} from "node:assert";
import sharp from "sharp";
const root=dirname(fileURLToPath(import.meta.url)),fixture=await Bun.file(join(root,"draw-svg-embedded-png-fixture.json")).json();
const original=await Bun.file("🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs").text();
const functions=original.slice(original.indexOf("fn sextet("),original.indexOf("\nfn decode_bytes("));
const uri=fixture.cases[0].uri,expected=Buffer.from(uri.split(",")[1],"base64");
assert.deepEqual([...await sharp(expected).ensureAlpha().raw().toBuffer()],fixture.rgba);
let rows=[];
for(let n of [0,1,2,3,7,1023,1024,1025,4095,4096,4097,32769]){
 let bytes=Buffer.from(Array.from({length:n},(_,i)=>(i*31+n)%256));
 rows.push([Buffer.from("data:image/png;base64,"+bytes.toString("base64")),[...bytes],true,n]);
}
rows.push([Buffer.from(uri),[...expected],true,expected.length]);
for(let x of ["Zh==","Zm9=","Zg=A","Zg==AAAA","%%%%","A"]) rows.push([Buffer.from("data:image/png;base64,"+x),[],false,100]);
rows.push([Buffer.from("data:image/png;base64,Zm9v"),[],false,2]);
const rustRows=rows.map(([input,output,valid,limit])=>`run(&[${[...input]}],&[${output}],${valid},${limit});`).join("\n");
const reader=join(root,"paged-png-data-uri-reader.rs");
const rust=`extern crate self as semio_framework_io_base64;
#[derive(Clone,Debug,PartialEq,Eq)] pub enum Base64Error{InvalidByte{index:usize,byte:u8},InvalidPadding,NonCanonicalTrailingBits}
${functions}
#[path=${JSON.stringify(reader)}] mod reader;
fn run(input:&[u8],expected:&[u8],valid:bool,limit:usize){
 let mut job=match reader::PagedPngDataUriReader::new(input.len(),limit){Ok(j)=>j,Err(_)=>{assert!(!valid);return}};
 let mut output=Vec::new();let mut steps=0usize;
 loop{let d=match job.demand(){Ok(d)=>d,Err(_)=>{assert!(!valid);break}};
  assert_eq!(job.demand().unwrap(),d);
  let result=match d{reader::Demand::Read(i)=>job.accept_byte(input[i]),reader::Demand::Write(b)=>{output.push(b);job.accept_write()},reader::Demand::Complete=>{assert!(valid);assert_eq!(output,expected);assert_eq!(job.emitted(),expected.len());break}};
  if result.is_err(){assert!(!valid);break}steps+=1;assert!(steps<input.len()*3+10);
 }
}
fn main(){${rustRows}println!("paged URI state machine: ${rows.length} cases passed");}`;
const out=join(root,"🗑️generated"),source=join(out,"paged-png-reader-test.rs"),binary=join(out,"paged-png-reader-test");
await Bun.write(source,rust);
let rustc=join(process.env.HOME,".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
let c=Bun.spawn([rustc,"--edition=2021",source,"-o",binary],{stdout:"inherit",stderr:"inherit"});if(await c.exited)process.exit(1);
let p=Bun.spawn([binary],{stdout:"inherit",stderr:"inherit"});process.exit(await p.exited);
