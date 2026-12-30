import {readFile} from "node:fs/promises";
import {resolve,dirname,relative,join} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=resolve("."), base="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/";
const manifests=[base+"🔗️backbone/📦️packages/🦀️rust/Cargo.toml",base+"⚙️engine/📦️packages/🦀️rust/Cargo.toml",base+"⚙️engine/🔭️derived-replay/📦️packages/🦀️rust/Cargo.toml"];
const read=async p=>{try{return await readFile(p)}catch(e){if(e.code==="ENOENT")return null;throw e}};
const cfg=["unix",'target_arch="aarch64"','target_os="macos"','target_family="unix"','target_endian="little"','target_pointer_width="64"','panic="unwind"'];
for(const m of manifests){const manifest=resolve(m),dir=dirname(manifest),toml=Bun.TOML.parse((await read(manifest)).toString());try{const inputs=await readRustSourceClosureV1([resolve(dir,toml.lib.path)],root,cfg,read,{manifestDirectory:dir,generated(){}},createRustSourceAnalysisV1(),false);console.log(JSON.stringify({package:toml.package.name,counts:rustSourceCountsV1(inputs),paths:inputs.map(x=>x.path)},null,2))}catch(e){console.error(toml.package.name,String(e));process.exitCode=1}}
const engine=Bun.TOML.parse((await read(resolve(manifests[1]))).toString());const edge=engine.dependencies["semio-os-store-backbone"];const dest=resolve(dirname(resolve(manifests[1])),edge.path,"Cargo.toml");const destination=Bun.TOML.parse((await read(dest)).toString());console.log(JSON.stringify({edge,manifest:relative(root,dest),package:destination.package.name,match:destination.package.name==="semio-os-store-backbone"}));if(destination.package.name!=="semio-os-store-backbone")process.exitCode=1;
