import {readFileSync,existsSync} from "node:fs";import {createHash} from "node:crypto";
import {buildArchiveSplit} from "./channel-archive-owner-stage";import {buildRetirement} from "./channel-retirement-helper-stage";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/";
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("writer anchor drift "+a);return s.replace(a,b)}
export function buildCombined(){
 const m=new Map([...buildArchiveSplit(),...buildRetirement()]);
 for(const [suffix,sha]of [["🗜️codec/🦀️.rs","84412eeb23f54bbf83ed8131c5e9ed246c4d8e8128600da971af2dd5ee08204e"],["🗜️codec/🧩️wire-combinators-and-writers/🦀️.rs","ddce7326e2ca13d1f50b4977be877be5a747efcf81b5bbec60c966c3119c522b"]]){
  const path=base+suffix,before=readFileSync(path,"utf8");if(createHash("sha256").update(before).digest("hex")!==sha)throw Error("writer preimage drift "+path);m.set(path,{before,after:before});
 }
 const f=m.get(base+"🗜️codec/🧩️wire-combinators-and-writers/🦀️.rs")!;
 const marker="#[cfg(test)]\nmod field_preflight_tests {",at=f.after.indexOf(marker);if(at<0)throw Error("writer law missing");
 const old=f.after.slice(at);
 let law=one(old,marker+"\n    use super::*;","use semio_os_channel::testkit::codec::{command_field_fits, CommandPageWriter};\nuse protocol::wire::command_ingress::{COMMAND_MAXIMUM_PAGES, COMMAND_PAGE_MAXIMUM_BYTES};");
 if(law.split('include_str!("🧪️field-preflight.json")').length!==3)throw Error("fixture anchor drift");
 law=law.replaceAll('include_str!("🧪️field-preflight.json")','include_str!("../../🗜️codec/🧩️wire-combinators-and-writers/🧪️field-preflight.json")');
 law=one(law,"writer.bytes, 0","writer.bytes_written(), 0").replace(/\n}\s*$/,"\n");
 const testPath=base+"🧪️tests/🎟️field-preflight/🦀️.rs";if(existsSync(testPath))throw Error("test target exists");m.set(testPath,{before:null,after:law});f.after=f.after.slice(0,at);
 f.after=one(f.after,"fn command_field_fits(","pub fn command_field_fits(");
 f.after=one(f.after,"pub(super) struct CommandPageWriter","pub struct CommandPageWriter");
 f.after=one(f.after,"pub(in super::super) fn try_new()","pub fn try_new()");
 f.after=one(f.after,"pub(super) fn write(&mut self,","pub fn write(&mut self,");
 f.after=one(f.after,"pub(in super::super) fn bytes(&mut self,","pub fn bytes(&mut self,");
 f.after=one(f.after,"pub(in super::super) fn finish(mut self)","pub fn finish(mut self)");
 f.after=one(f.after,"impl CommandPageWriter {","impl CommandPageWriter {\n    #[cfg(feature = \"testkit\")]\n    pub fn bytes_written(&self) -> usize { self.bytes }");
 const codec=m.get(base+"🗜️codec/🦀️.rs")!;codec.after=one(codec.after,"pub(super) use wire_combinators_and_writers::*;","pub(super) use wire_combinators_and_writers::*;\n#[cfg(feature = \"testkit\")]\npub use wire_combinators_and_writers::{command_field_fits, CommandPageWriter};");
 m.get(base+"🧪️tests/🪤️companion/🦀️.rs")!.after+='\n#[path = "../🎟️field-preflight/🦀️.rs"]\nmod field_preflight_tests;\n';
 return m
}
if(import.meta.main)console.log(JSON.stringify({files:buildCombined().size}));
