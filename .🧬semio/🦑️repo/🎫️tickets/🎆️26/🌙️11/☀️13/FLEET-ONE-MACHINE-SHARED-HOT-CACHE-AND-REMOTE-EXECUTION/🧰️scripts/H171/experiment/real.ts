import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {PROFILES,cleanup,findRoot,measure,toolchainVersion,type Crate,type Row,compact,type Variant,type Hooks} from "./lib.ts";

const HASH="🧰️framework/🔨️modules/🔏️hash",COMPUTE="🧰️framework/🔨️modules/◻️2d/🧮️compute",WORKSPACE="🧰️framework/🔨️modules/📁️filesystem/📝️workspace";
function copyTree(from:string,to:string):void{
 for(const name of readdirSync(from)){
  if(name==="node_modules"||name==="dist"||name==="target")continue;
  const source=join(from,name),stat=statSync(source),target=join(to,name);
  if(stat.isDirectory())copyTree(source,target);
  else if(name.endsWith(".rs")){mkdirSync(dirname(target),{recursive:true});copyFileSync(source,target);}
 }
}
const once=(text:string,from:string,to:string)=>{const at=text.indexOf(from);if(at<0||text.indexOf(from,at+1)>=0)return undefined;return text.replace(from,()=>to);};
const edit=(from:string,to:string)=>(files:Record<string,string>)=>{const t=once(files.semio_framework_hash!,from,to);return t===undefined?undefined:{...files,semio_framework_hash:t};};
const VARIANTS:Variant[]=[
 {id:"Ra",kind:"a private fn body, same length, output changes (HMAC padding byte)",edit:edit("block[32] = 0x80;","block[32] = 0x81;"),note:""},
 {id:"Ra2",kind:"a private fn body gains a line, behaviour equal",edit:edit("let mut digest = [0; 32];\n    for (chunk, word)","let mut digest = [0; 32];\n    let _unused = digest.len();\n    for (chunk, word)"),note:""},
 {id:"Rb",kind:"b pub non-generic fn body, same length, output changes (hex digits upper case)",edit:edit("b\"0123456789abcdef\"","b\"0123456789ABCDEF\""),note:""},
 {id:"Rb2",kind:"b pub non-generic fn body, longer, behaviour equal",edit:edit("pub fn hash_bytes(bytes: &[u8]) -> String {\n    hash(bytes).to_hex()","pub fn hash_bytes(bytes: &[u8]) -> String {\n    let digest = hash(bytes);\n    digest.to_hex()"),note:""},
 {id:"Rc1",kind:"c generic fn body (hash_parts separator)",edit:edit("hasher.update(part.as_ref());\n        hasher.update(b\"\\x1f\");","hasher.update(part.as_ref());\n        hasher.update(b\"\\x1e\");"),note:""},
 {id:"Rd",kind:"d signature change (hash_bytes gains a parameter), dependants do not compile",edit:edit("pub fn hash_bytes(bytes: &[u8]) -> String {","pub fn hash_bytes(bytes: &[u8], _salt: u8) -> String {"),note:""},
 {id:"Re1",kind:"e private item added at the end",edit:(files)=>({...files,semio_framework_hash:files.semio_framework_hash!+"\nfn unused_private() -> u32 { 1 }\n"}),note:""},
 {id:"Re2",kind:"e private item added in the middle",edit:edit("pub fn hash_parts<S: AsRef<[u8]>>","fn unused_private() -> u32 { 1 }\n\npub fn hash_parts<S: AsRef<[u8]>>"),note:""},
];
const PROBE=`pub fn go()->String{
 let k=semio_framework_2d_compute::EngineCache::engine_key("e",b"in");
 format!("{}|{}|{}|{}|{}",semio_framework_hash::hex_lower(&k.0),semio_framework_hash::hash_parts(&["a","b"]),semio_framework_hash::sha256_hex(b"abc"),semio_framework_hash::hex_lower(&semio_framework_hash::HmacSha256::new(b"k").mac32(&[7u8;32])),semio_framework_hash::hash_bytes(b"x"))
}
`;
const LOW="semio_framework_hash";
const mask=async():Promise<Hooks|undefined>=>{
 const key=(texts:Record<string,string>)=>texts[LOW]!;
 const live=await import(join(findRoot(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔭️interface/🟦️.ts")),staged=await import("./iface/🟦️.ts");
 const digest=(module:typeof staged)=>(texts:Record<string,string>)=>module.interfaceDigestV1([{name:"lib.rs",bytes:Buffer.from(key(texts))}]).digest as string;
 return{masks:{live:digest(live as never),staged:digest(staged)},archive:bytes=>({digest:staged.exportsDigestV1(bytes),names:staged.archiveSymbolsV1(bytes)})};
};

export async function main(profileId:string):Promise<string>{
 const profile=PROFILES[profileId]!,root=findRoot(),src=realpathSync(mkdtempSync(join(tmpdir(),"h171-real-")));
 for(const dir of [HASH,COMPUTE,WORKSPACE])copyTree(join(root,dir),join(src,relative("🧰️framework",dir)));
 const hashFile=join(src,relative("🧰️framework",HASH),"🦀️.rs"),glue=join(src,relative("🧰️framework",HASH),"📦️packages/🦀️rust/🦀️.rs");
 const probe=join(src,"probe.rs"),mainFile=join(src,"main.rs");
 writeFileSync(probe,PROBE);writeFileSync(mainFile,"fn main(){ println!(\"{}\", probe::go()); let _=semio_framework_filesystem_workspace::MAXIMUM_FILE_BYTES; }\n");
 const crates:Crate[]=[
  {name:"semio_framework_hash",source:glue,externs:[],low:true},
  {name:"semio_framework_2d_compute",source:join(src,relative("🧰️framework",COMPUTE),"🦀️.rs"),externs:["semio_framework_hash"]},
  {name:"semio_framework_filesystem_workspace",source:join(src,relative("🧰️framework",WORKSPACE),"🦀️.rs"),externs:["semio_framework_hash"]},
  {name:"probe",source:probe,externs:["semio_framework_hash","semio_framework_2d_compute"]},
 ];
 const base={semio_framework_hash:readFileSync(join(root,HASH,"🦀️.rs"),"utf8")};
 const writeSources=(texts:Record<string,string>)=>{writeFileSync(hashFile,texts.semio_framework_hash!);};
 const masked=await mask();
 const flagsOf=(crate:Crate)=>crate.low?profile.libA:profile.lib;
 const rows:Row[]=[];
 for(const variant of [undefined,...VARIANTS]){const row=measure(profile,crates,mainFile,base,variant,writeSources,flagsOf,masked);rows.push(row);}
 cleanup();
 return toolchainVersion()+" PROFILE real "+profile.id+"\n"+rows.map(row=>"TRUTH "+compact(row)).join("\n");
}
