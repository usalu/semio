const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");
const {spawnSync}=require("node:child_process");
const [editor,zipPath,python,mode]=process.argv.slice(2);
const source=fs.readFileSync(path.join(editor,"📄️document/🚚️downloads/🦀️.rs"),"utf8");
const bundle=source.match(/^#\[derive\(Default\)\]\npub struct OutputBundle[\s\S]+?\n\}/m)[0];
const implementation=source.match(/^impl OutputBundle \{[\s\S]+?\n\}/m)[0];
const archive=fs.readFileSync(zipPath,"utf8").split("/// 🗂️ One entry of a parsed central directory.")[0]
    .replace("use crate::{deflate, inflate, DeflateError};","use super::{deflate, DeflateError};");
const fixtures=JSON.parse(fs.readFileSync(path.join(__dirname,"pdf-output-bundle-fixtures.json"),"utf8"));
const output=path.join(__dirname,"🗑️generated");
const sourcePath=path.join(output,"pdf-output-bundle-atomic-check.rs");
const binary=path.join(output,process.platform==="win32"?"pdf-output-bundle-atomic-check.exe":"pdf-output-bundle-atomic-check");
const targets=fixtures.map((row,index)=>({row,index,base:path.join(output,"pdf-output-bundle-check-"+index)}));
const literal=value=>'r###"'+value+'"###';
const code=[
'#![allow(dead_code, unused_mut)]',
'use std::fs;',
'#[derive(Clone,Debug,PartialEq,Eq)] struct DeflateError;',
'use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};',
'static COMPRESSION_CALLS:AtomicUsize=AtomicUsize::new(0);',
'fn deflate(bytes:&[u8])->Vec<u8> {',
'    COMPRESSION_CALLS.fetch_add(1,Relaxed);',
'    let count=u16::try_from(bytes.len()).unwrap(); let mut output=vec![1];',
'    output.extend_from_slice(&count.to_le_bytes());output.extend_from_slice(&(!count).to_le_bytes());output.extend_from_slice(bytes);output',
'}',
'mod archive {',archive,'}',
'use archive::ZipWriter;',
'type Fault=String;',
'fn fault(text:String)->Fault{text}',
'pub struct OutputFile{pub name:String,pub mime_type:&\'static str,pub bytes:Vec<u8>}',
'type ArtifactDownloadOutput=OutputFile;',
'fn paged_download(file:OutputFile)->Result<ArtifactDownloadOutput,Fault>{Ok(file)}',
bundle,source.match(/^#\[derive\(Default\)\]\nenum OutputState \{[\s\S]+?\n\}/m)?.[0]??"",implementation,
'fn main(){',
'let mut rejected=ZipWriter::new(); let long_name="é".repeat(32768);',
'assert!(rejected.add(&long_name,b"unneeded").is_err());',
process.env.PDF_STAGE_ZIP_NAME_OLD==="on" ? 'assert_eq!(COMPRESSION_CALLS.load(Relaxed),1);' : 'assert_eq!(COMPRESSION_CALLS.load(Relaxed),0);',
...targets.map(({row,base})=>'{ let mut bundle=OutputBundle::default();\n'
  +row.files.map((file,i)=>'assert_eq!(bundle.push(OutputFile{name:'+literal(file.name)+'.repeat('+(file.repeat??1)+'),mime_type:"text/plain",bytes:'+literal(file.body)+'.as_bytes().to_vec()}).is_ok(),'+row.accepted[i]+');').join("\n")
  +'\nlet file=bundle.download("result.zip").unwrap();\n'
  +'if let Some(file)=file { fs::write('+literal(path.resolve(base+".data"))+',file.bytes).unwrap();fs::write('+literal(path.resolve(base+".name"))+',file.name).unwrap(); }'
  +'else { fs::write('+literal(path.resolve(base+".name"))+', "").unwrap(); }\n}'),
'}'
].join("\n");
fs.writeFileSync(sourcePath,code);
const run=(exe,args)=>spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),0);
assert.equal(run(python,[path.join(__dirname,"pdf-output-bundle-oracle.py"),output,...(mode==="--before"?["--before"]:[])]),0);
