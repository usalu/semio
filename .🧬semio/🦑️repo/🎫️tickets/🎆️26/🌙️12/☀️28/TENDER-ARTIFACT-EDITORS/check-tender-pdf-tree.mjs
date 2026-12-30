import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdir, writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
const ticket = new URL('./', import.meta.url);
const dir = new URL('🗑️generated/tender-pdf-tree/', ticket);
await mkdir(dir, {recursive:true});
const source = fileURLToPath(new URL('guard.rs', dir));
const binary = fileURLToPath(new URL(process.platform === 'win32' ? 'guard.exe' : 'guard', dir));
const reader = fileURLToPath(new URL('pdf-adapter/reader.rs', ticket));
await writeFile(source, `#![allow(dead_code)]
extern crate self as semio_s_artifact_stdio_pdf_io_export;
extern crate self as semio_tendering;
#[derive(Clone,Debug)] pub struct Tender;
pub struct PdfSourceCandidate<'a>{pub name:&'a str,pub bytes:&'a [u8]}
pub struct FakeFile<'a>{pub bytes:&'a [u8]}
pub struct FakeSource<'a>{pub tender:Tender,pub doc:&'a [u8]}
impl<'a> FakeSource<'a>{pub fn tender(&self)->&Tender{&self.tender} pub fn document(&self)->FakeFile<'a>{FakeFile{bytes:self.doc}} pub fn original(&self)->Option<FakeFile<'a>>{None}}
pub fn recover_pdf_source<'a>(_:impl IntoIterator<Item=PdfSourceCandidate<'a>>,_:impl FnMut()->Result<(),String>)->Result<Option<FakeSource<'a>>,String>{Ok(None)}
pub mod standards { pub mod v1_7 { pub mod subsets { pub mod base {
 pub mod io { pub mod import { pub fn decode_pdf(_: &[u8])->Result<super::super::schema::snapshot::PdfSnapshot,String>{Err("unused test stub".into())} } pub mod text_string {pub fn decode_text_string(value:&[u8])->String{if value.starts_with(&[254,255]){String::from_utf16(&value[2..].chunks_exact(2).map(|p|u16::from_be_bytes([p[0],p[1]])).collect::<Vec<_>>()).unwrap()}else{String::from_utf8(value.to_vec()).unwrap()}}} }
 pub mod schema {pub mod snapshot {
 #[derive(Clone,Copy,Debug,Eq,PartialEq,Hash)] pub struct ObjRef(pub u32);
 #[derive(Clone,Debug,PartialEq)] pub struct PdfDictEntry{pub key:String,pub value:PdfObject}
 #[derive(Clone,Debug,PartialEq)] pub struct Paged(pub Vec<u8>); impl Paged{pub fn len(&self)->usize{self.0.len()}pub fn iter(&self)->impl Iterator<Item=u8>+'_ {self.0.iter().copied()}}
 #[derive(Clone,Debug,PartialEq)] pub enum PdfObject{Text(String),Name(String),Str(Vec<u8>),Ref(ObjRef),Array(Vec<PdfObject>),Dict(Vec<PdfDictEntry>),Stream{data:Paged}}
 impl PdfObject {pub fn as_ref(&self)->Option<ObjRef>{if let Self::Ref(id)=self{Some(*id)}else{None}} pub fn as_array(&self)->Option<&[Self]>{if let Self::Array(v)=self{Some(v)}else{None}} pub fn as_dict(&self)->Option<&[PdfDictEntry]>{if let Self::Dict(v)=self{Some(v)}else{None}} pub fn as_name(&self)->Option<&str>{if let Self::Name(s)=self{Some(s)}else{None}} pub fn dict_get(&self,key:&str)->Option<&Self>{self.as_dict()?.iter().find(|e|e.key==key).map(|e|&e.value)}}
 pub struct Indirect{pub id:ObjRef,pub value:PdfObject} pub struct Embedded{pub id:String,pub file_name:String,pub listed:bool,pub data:Vec<u8>}
 pub struct PdfSnapshot{pub objects:Vec<Indirect>,pub trailer:Vec<PdfDictEntry>,pub embedded_files:Vec<Embedded>}
 } }
} } } }
#[path=${JSON.stringify(reader)}] mod reader;
use standards::v1_7::subsets::base::schema::snapshot::*;
fn e(key:&str,value:PdfObject)->PdfDictEntry{PdfDictEntry{key:key.into(),value}}
fn build()->PdfSnapshot {use PdfObject::*;let name="tendering.json";let source=b"source".to_vec();PdfSnapshot {trailer:vec![e("Root",Ref(ObjRef(1)))],objects:vec![Indirect{id:ObjRef(1),value:Dict(vec![e("Names",Dict(vec![e("EmbeddedFiles",Dict(vec![e("Names",Array(vec![Str(name.as_bytes().to_vec()),Ref(ObjRef(2))]))]))]))])},Indirect{id:ObjRef(2),value:Dict(vec![e("Type",Name("Filespec".into())),e("F",Str(name.as_bytes().to_vec())),e("UF",Str(name.as_bytes().to_vec())),e("EF",Dict(vec![e("F",Ref(ObjRef(3))),e("UF",Ref(ObjRef(3)))]))])},Indirect{id:ObjRef(3),value:Stream{data:Paged(source.clone())}}],embedded_files:vec![Embedded{id:name.into(),file_name:name.into(),listed:true,data:source}]}}
fn check(p:&PdfSnapshot)->Result<Vec<PdfSourceCandidate<'_>>,String>{reader::source_entries(p,&mut||Ok(()))}
fn main(){use PdfObject::*;let p=build();assert_eq!(check(&p).unwrap()[0].bytes,b"source");
 let mut p=build();p.embedded_files[0].data.push(0);assert!(check(&p).is_err());
 let mut p=build();p.embedded_files[0].file_name="other".into();assert!(check(&p).is_err());
 let mut p=build();if let Dict(v)=&mut p.objects[1].value{v.push(e("F",Str(b"other".to_vec())))}assert!(check(&p).is_err());
 let mut p=build();p.objects[1].value=Ref(ObjRef(2));assert!(check(&p).is_err());
 let mut p=build();p.objects[2].value=Dict(vec![]);assert!(check(&p).is_err());
 let mut p=build();p.trailer.push(e("Root",Ref(ObjRef(1))));assert!(check(&p).is_err());
 let mut p=build();p.embedded_files.clear();assert!(check(&p).is_err());
 let mut p=build();if let Dict(c)=&mut p.objects[0].value{if let Dict(n)=&mut c[0].value{if let Dict(t)=&mut n[0].value{if let Array(a)=&mut t[0].value{a.extend([Str(b"tendering.json".to_vec()),Ref(ObjRef(2))])}}}}assert!(check(&p).is_err());
 let mut p=build();if let Dict(c)=&mut p.objects[0].value{if let Dict(n)=&mut c[0].value{if let Dict(t)=&mut n[0].value{if let Array(a)=&mut t[0].value{a.extend([Str(b"alias.txt".to_vec()),Ref(ObjRef(2))])}}}}assert!(check(&p).is_err());
 let mut p=build();p.embedded_files.push(Embedded{id:"tendering.json".into(),file_name:"tendering.json".into(),listed:true,data:b"source".to_vec()});assert!(check(&p).is_err());
 let p=build();let mut calls=0;assert!(reader::source_entries(&p,&mut||{calls+=1;Err("cancelled".into())}).is_err());assert_eq!(calls,1);
 let mut p=build();let mut u=vec![254,255];u.extend("tendering.json".encode_utf16().flat_map(u16::to_be_bytes));if let Dict(c)=&mut p.objects[0].value{if let Dict(n)=&mut c[0].value{if let Dict(t)=&mut n[0].value{if let Array(a)=&mut t[0].value{a[0]=Str(u)}}}}assert_eq!(check(&p).unwrap().len(),1);
 println!("raw name-tree guard passed thirteen synthetic graph cases; shared PDF decoder was not exercised");}
`);
const compile=spawnSync('rustc',['--edition=2021','-A','dead_code',source,'-o',binary],{encoding:'utf8'});
assert.equal(compile.status,0,compile.stderr);
const run=spawnSync(binary,[],{encoding:'utf8'});
assert.equal(run.status,0,run.stderr);
console.log(run.stdout.trim());
