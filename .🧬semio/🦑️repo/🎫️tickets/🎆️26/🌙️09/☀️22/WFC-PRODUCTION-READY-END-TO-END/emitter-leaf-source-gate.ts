import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
const root=resolve(process.argv[2]??".");const mode=process.argv[3]??"check";
const source=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/";
const os="🧰️framework/🛍️products/💻️os/";
for(const [path,anchors] of [
 ["📦️packages/🦀️rust/🦀️.rs",["pub use semio_os_vcs as os_vcs;","pub use semio_os_identity as os_identity;"]],
 ["🔨️modules/🌿️vcs/🦀️.rs",["pub use semio_os_vcs_entity_identity as entity_identity;"]],
 ["🔨️modules/🌿️vcs/🚪️io/💾️binary/🪪️entity-identity/🎛️control/🦀️.rs",["pub struct EntityIdentityAuthority", "pub trait OriginalOperationReceiving", "pub struct OriginalOperationReceipt"]],
 ["🔨️modules/🪪️identity/🦀️.rs",["pub fn entropy_u64", "pub fn fill_entropy"]],
 ["🔨️modules/📡️spr/🧵️channel/🦀️.rs",["pub const CHANNEL_VERSION", "pub fn admit_guest_channel_version"]],
] as const){const text=(await readFile(resolve(root,os,path))).toString();for(const anchor of anchors)if(!text.includes(anchor))throw Error(path+" missing "+anchor)}
const read=async(path:string)=>{try{return await readFile(path)}catch(e:any){if(e.code==="ENOENT"||e.code==="ENOTDIR")return null;throw e}};
for(const name of ["🏃️runtime","🚪️io/📞️imports"]){
 const entry=resolve(root,base,name,"🦀️.rs"),manifest=resolve(root,base,name,"📦️packages/🦀️rust");
 const files=await source.readRustSourceClosureV1([entry],root,[],read,{manifestDirectory:manifest,generated:()=>{}},undefined,false);
 const selected=(await Promise.all(files.filter((f:any)=>f.kind==="source").map(async(f:any)=>source.selectRustSourceV1((await readFile(resolve(root,f.path))).toString(),[],f.path)))).join("\n");
 const kernel=selected.includes("semio_os_kernel");
 if(mode==="baseline"&&!kernel)throw Error(name+" baseline did not find actual kernel references");
 if(mode!=="baseline"&&kernel)throw Error(name+" retains a selected kernel reference");
 if(mode!=="baseline"){
  for(const anchor of ["semio_os_vcs_entity_identity::control::OriginalOperationReceiving","semio_os_identity::entropy_u64"]){if(!selected.includes(anchor))throw Error(name+" lacks canonical "+anchor)}
  if(name==="🏃️runtime"&&(!selected.includes("semio_os_channel::CHANNEL_VERSION")||!selected.includes("semio_os_channel::admit_guest_channel_version")))throw Error("runtime channel version/admission not retained");
 }
 console.log(JSON.stringify({name,files:files.length,kernel}));
}
const emitter=(await readFile(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛂️descriptor-emission/🦀️.rs"))).toString();
for(const anchor of ['Some("capabilities")','Some("describe")','Some("codecs")','"--prepare-actor"','describe_with_codec_origin_observed','codec_pack_schema_hash_observed'])if(!emitter.includes(anchor))throw Error("emitter command missing: "+anchor);
console.log("all existing emitter command anchors remain");
