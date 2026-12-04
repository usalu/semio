import assert from "node:assert/strict";
import {constants,copyFileSync,mkdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),module=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot"),load=(name:string)=>import(pathToFileURL(join(module,name)).href);
const {snapshotSelectedCutV1}=await load("🧊️frozen/🗂️selection/🟦️.ts"),{snapshotCutV1}=await load("🧊️frozen/🟦️.ts");
const base=join(import.meta.dir,"🗑️generated/selection-comparison"),cut=join(base,"held.manifest.json");
mkdirSync(base,{recursive:true});copyFileSync(process.argv[3]!,cut,constants.COPYFILE_FICLONE);
process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=process.argv[2]!;
const {ownWrites}=JSON.parse(readFileSync(join(module,"🔣️.json"),"utf8"));
const paths=["Cargo.toml","package.json","missing/Cargo.lock","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts"];
const reference=()=>{
 const full=snapshotCutV1(base,"held"),hashes=new Map();
 for(const path of paths)if(full.hashes.has(path))hashes.set(path,full.hashes.get(path));
 return {files:full.prints.size,hashes,lockfiles:full.lockfiles,owned:[...full.prints.keys()].filter(path=>ownWrites.names.includes(path.split("/").at(-1))).sort()};
};
const expected=reference();
for(const native of [true,false,false,true,true,false]){
 const started=performance.now(),row=native?await snapshotSelectedCutV1(cut,paths,ownWrites.names):reference();
 const ms=performance.now()-started;assert(row);assert.deepEqual(row,expected);
 console.log(JSON.stringify({native,ms,files:row.files,selected:row.hashes.size,locks:row.lockfiles.size,owned:row.owned.length}));
}
