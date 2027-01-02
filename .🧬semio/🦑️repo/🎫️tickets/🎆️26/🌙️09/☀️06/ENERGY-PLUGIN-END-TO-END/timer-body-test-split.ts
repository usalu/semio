import {readFileSync,existsSync} from "node:fs";import {createHash} from "node:crypto";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/";
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("body split anchor drift");return s.replace(a,b)}
export function buildBodySplit(){
 const m=new Map<string,{before:string|null,after:string}>();for(const [suffix,sha]of [["📖️body/🧪️tests/🔬️unit/🦀️.rs","b93b98839260d34f9ec893e759bbd85c4fc8e6d35df18c47ccd71cc64433d986"],["📦️packages/🦀️rust/Cargo.toml","be40cdca4a3e10bc75aada83c5e90008a334df81d02f14f054e82d774eed783d"]]){
 const path=base+suffix,before=readFileSync(path,"utf8");if(createHash("sha256").update(before).digest("hex")!==sha)throw Error("body split preimage drift "+path);m.set(path,{before,after:before})}
 const unit=m.get(base+"📖️body/🧪️tests/🔬️unit/🦀️.rs")!,source=unit.after;
 const second="#[semio_framework_async_macros::async_test]\nasync fn collect_reassembles_the_full_poll_buffer()",i=source.indexOf(second),helperEnd=source.indexOf("#[semio_framework_async_macros::async_test]");
 if(i<0||helperEnd<0)throw Error("body test boundary missing");
 let moved="use semio_plugin_actor_host::BodyReader;\n"+source.slice(source.indexOf("/// ⏳️"),helperEnd)+source.slice(i);
 moved=one(moved,"BodyReader::poll_buffered(vec![7u8; 1000]).await","BodyReader::Poll { bytes: vec![7u8; 1000], consumed: 0 }");
 moved=one(moved,"BodyReader::poll_buffered(vec![1u8; 100]).await","BodyReader::Poll { bytes: vec![1u8; 100], consumed: 0 }");
 moved=one(moved,"BodyReader::poll_buffered(Vec::new()).await","BodyReader::Poll { bytes: Vec::new(), consumed: 0 }");
 const target=base+"📖️body/🧪️tests/🔬️public/🦀️.rs";if(existsSync(target))throw Error("public target exists");
 m.set(target,{before:null,after:moved});unit.after=source.slice(0,i);
 const cargo=m.get(base+"📦️packages/🦀️rust/Cargo.toml")!,anchor='[[test]]\nname = "request-registry"';
 cargo.after=one(cargo.after,anchor,'[[test]]\nname = "body-public"\npath = "../../📖️body/🧪️tests/🔬️public/🦀️.rs"\n\n'+anchor);
 return m
}
if(import.meta.main)console.log(JSON.stringify({files:buildBodySplit().size}));
