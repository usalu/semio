/** 🧪️ Compares standalone Rust metadata with the existing sender and UTF-8 byte oracle. */
import Ajv2020 from "ajv/dist/2020.js";
import {strict as assert} from "node:assert";
import {unlink} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {sendOriginalMedia} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts";
const fixture=await Bun.file(new URL("original-media-metadata.json",import.meta.url)).json();
const schema=await Bun.file(new URL("original-media-metadata.schema.json",import.meta.url)).json();
assert.equal(new Ajv2020({strict:true}).compile(schema)(fixture),true);
const cases=[...fixture.cases,{name:"𐍈".repeat(255),mediaType:"image/png",valid:true},{name:"𐍈".repeat(256),mediaType:"image/png",valid:false}];
const loan={operationId:"0000000000000013",generation:"0000000000000007",instanceId:1,documentId:"drawing",baseRevision:"0".repeat(64)};
for(const row of cases){
 const frames:unknown[]=[];const source={name:row.name,type:row.mediaType,size:1,slice:()=>({arrayBuffer:async()=>new Uint8Array([7]).buffer})};
 const send=sendOriginalMedia(loan,source,8,async frame=>{frames.push(frame);},{signal:new AbortController().signal,current:()=>true,progress:()=>{}});
 if(row.valid){await send;assert.equal((frames[0] as {name:string}).name,row.name);}else await assert.rejects(send);
}
const candidate=fileURLToPath(new URL("original-media-metadata-candidate.rs",import.meta.url));
const src=new URL("🗑️generated/original-media-metadata-test.rs",import.meta.url),bin=new URL("🗑️generated/original-media-metadata-test",import.meta.url);
const checks=cases.map((row:{name:string;mediaType:string;valid:boolean})=>{const name=JSON.stringify(row.name),media=JSON.stringify(row.mediaType);return row.valid?`{ let x=OriginalMediaMetadata::new(${name},${media}).unwrap(); assert_eq!(x.name(),${name}); assert_eq!(x.media_type(),${media}); assert_eq!(OriginalMediaMetadata::copy_work(${name},${media}),Some(std::mem::size_of::<OriginalMediaMetadata>() as u64 + 3 * ${new TextEncoder().encode(row.name+row.mediaType).length})); }`:`assert!(OriginalMediaMetadata::new(${name},${media}).is_none());`;}).join("\n");
await Bun.write(src,`#[path=${JSON.stringify(candidate)}] mod metadata;\nuse metadata::*;\n#[test] fn neutral_metadata(){ ${checks} }\n`);
try{
 const lookup=Bun.spawnSync(["rustup","which","rustc"]),rustc=new TextDecoder().decode(lookup.stdout).trim();
 const build=Bun.spawnSync([rustc,"--edition=2024","--test",fileURLToPath(src),"-o",fileURLToPath(bin)],{stdout:"inherit",stderr:"inherit"});if(build.exitCode!==0)throw Error("metadata fixture compile failed");
 const run=Bun.spawnSync([fileURLToPath(bin)],{stdout:"inherit",stderr:"inherit"});if(run.exitCode!==0)throw Error("metadata fixture failed");
}finally{await unlink(src).catch(()=>{});await unlink(bin).catch(()=>{});}
console.log(`fixed metadata agrees with sender and UTF-8 oracle on ${cases.length} cases`);
