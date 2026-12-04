import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),module=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/🟦️.ts");
const frozen=await import(pathToFileURL(module).href),scratch=mkdtempSync(join(import.meta.dir,"🗑️generated/verdict-"));
const liveRoot=join(scratch,"live"),snapshotRoot=join(scratch,"frozen"),usedFile=join(scratch,"used");
try{
 mkdirSync(liveRoot);mkdirSync(snapshotRoot);
 const paths=Array.from({length:1030},(_,index)=>"file-"+index+".ts");
 for(const [index,name] of paths.entries()){
  writeFileSync(join(snapshotRoot,name),"v"+index);
  if(index!==14)writeFileSync(join(liveRoot,name),index===3||index===13?"new":"v"+index);
 }
 if(process.platform!=="win32"){
  for(const directory of [snapshotRoot,liveRoot])symlinkSync("file-13.ts",join(directory,"link.ts"));
  paths.push("link.ts");
 }
 paths.push("missing.ts");
 frozen.snapshotRecordUsedV1({SEMIO_SOURCE_SNAPSHOT_USED:usedFile},paths);
 const expected=["file-13.ts","file-14.ts",...(process.platform==="win32"?[]:["link.ts"])];
 const request={liveRoot,snapshotRoot,usedFile,adopted:new Map([["file-3.ts",createHash("sha256").update("new").digest("hex")]]),readCut:()=>({prints:new Map(),hashes:new Map()}),heavyMembers:[]};
 for(const executable of [undefined,process.argv[2],process.argv[2],undefined]){
  const before=performance.now();
  const verdict=await frozen.snapshotJudgeV1({...request,environment:{SEMIO_ADMITTED_SOURCE_DIGESTS_V1:executable?"1":undefined,SEMIO_TOOL_SOURCE_SNAPSHOT:executable}});
  assert.equal(verdict.used,paths.length);assert.deepEqual(verdict.changed,expected);
  console.log(JSON.stringify({native:!!executable,used:verdict.used,changed:verdict.changed,ms:performance.now()-before}));
 }
}finally{rmSync(scratch,{recursive:true,force:true});}
