import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {readFile} from "node:fs/promises";
const root=process.cwd(),directory=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const source=await import(pathToFileURL(join(directory,"📸️snapshot/🟦️.ts")).href);
const frozen=await import(pathToFileURL(join(directory,"📸️snapshot/🧊️frozen/🟦️.ts")).href);
const heavyMembers=JSON.parse(await readFile(join(directory,"🚉️land/🔣️.json"),"utf8")).overlay.heavyMembers;
const limits=source.readSnapshotPolicyV1(),prints=await source.snapshotObservedFilesV1(root,heavyMembers,limits);
assert.equal(typeof prints.get("Cargo.toml"),"string");
prints.delete("Cargo.toml");
const request={liveRoot:root,snapshotRoot:root,usedFile:join(import.meta.dir,"🗑️generated","unused-verdict-record"),heavyMembers,cut:{prints,hashes:new Map()},adopted:new Map()};
for(const useNative of [false,true]){
 const start=performance.now(),result=useNative?await frozen.snapshotJudgeV1(request,limits):frozen.snapshotWholeVerdictV1(request,limits);
 assert.equal(result.kind,"void");assert.equal(result.used,prints.size);assert(result.changed.includes("Cargo.toml"));
 console.log(JSON.stringify({native:useNative,files:result.used,milliseconds:performance.now()-start,changed:result.changed.length}));
}
