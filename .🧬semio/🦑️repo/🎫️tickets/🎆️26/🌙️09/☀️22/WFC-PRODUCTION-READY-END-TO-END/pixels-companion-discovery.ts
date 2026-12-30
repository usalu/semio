/** 🧪️ Checks the normal companion test source entry and its embedded fixture without compiling. */
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root=process.cwd();
const base="🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🥣️companion";
const read=async(path:string)=>{try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error}};
const cfg=["test","target_arch=wasm32","target_os=wasi","target_env=p2","target_vendor=unknown","target_family=wasm","target_pointer_width=32","target_endian=little"];
const inputs=await readRustSourceClosureV1([resolve(base,"🦀️.rs")],root,cfg,read,{manifestDirectory:resolve(base,"📦️packages/🦀️rust"),generated(){}},createRustSourceAnalysisV1(12*1024*1024));
const target=base+"/🎨paged-sources/🦀️.rs", fixture=base+"/🎨paged-sources/🔣️.json";
if(!inputs.some(item=>item.path===target)||!inputs.some(item=>item.path===fixture))throw Error("test source or fixture absent from the scoped test closure");
const source=await readFile(target,"utf8");
if(!source.includes("#[test]\nfn paged_and_contiguous_sources_match_across_the_physical_leaf_boundary()"))throw Error("the named test is not declared");
console.log(JSON.stringify({test:"paged_and_contiguous_sources_match_across_the_physical_leaf_boundary",source:target,fixture,counts:rustSourceCountsV1(inputs)},null,2));
