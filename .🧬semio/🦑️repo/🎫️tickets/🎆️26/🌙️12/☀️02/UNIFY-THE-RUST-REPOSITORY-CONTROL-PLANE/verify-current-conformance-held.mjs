/** 🧬️ Maintains real derived receipts in a private directory and checks held observations against them. */
import assert from "node:assert/strict";
import {lstatSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [checkout,artifacts]=process.argv.slice(2);
const library=resolve(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const stamps=join(library,"🏗️build/🕸️graph/📥️inference/🔖️stamps");
const directory=join(stamps,"🧮️conformance");
const {CONFORMANCE_CORPUS_V1,closureFilesV1,observeConformanceKeyV1,readBoundedConformanceStampV1,resolveStampV1,sha256V1}=await import(pathToFileURL(join(directory,"🟨️.mjs")).href);
const {RUNNERS_V1}=await import(pathToFileURL(join(directory,"🏃️runners/🟨️.mjs")).href);
const protocol=JSON.parse(readFileSync(join(stamps,"🧬️schema/🔣️.json"),"utf8")).definitions.Protocol.const;
const recordDirectory=mkdtempSync(join(artifacts,"capture-receipts-"));
const codeFiles=["🟨️.mjs","🔣️.json","🏃️runners/🟨️.mjs","🧬️schema/🔣️.json"].map(name=>relative(library,join(directory,name)));
try{
 const receipts=new Map(),held=new Map();
 for(const id of protocol.derived){
  const declared=protocol.inferrers[id].stamp;
  const provider=CONFORMANCE_CORPUS_V1.providers[id];
  const result=await resolveStampV1({id,declared,root:library,directory:recordDirectory,runners:RUNNERS_V1,codeFiles});
  assert.equal(result.status,"computed",result.reason);
  receipts.set(id,result);
  for(const name of new Set([...closureFilesV1(provider.entries,library),...provider.schemas,...Object.values(provider.fixtures),...codeFiles])){
   const path=resolve(library,name);
   if(held.has(path))continue;
   const bytes=readFileSync(path);
   held.set(path,{bytes,sha256:sha256V1(bytes)});
  }
 }
 for(let iteration=0;iteration<8;iteration++){
  const start=performance.now(),negative=new Set(),results=[];
  const fileExists=path=>{
   if(held.has(path))return true;
   if(negative.has(path))return false;
   const entry=lstatSync(path,{throwIfNoEntry:false});
   assert(entry===undefined||entry.isDirectory());
   negative.add(path);
   return false;
  };
  const requireHeld=path=>{assert(held.has(path),path);return held.get(path);};
  for(const id of protocol.derived){
   const declared=protocol.inferrers[id].stamp,provider=CONFORMANCE_CORPUS_V1.providers[id];
   const digest=observeConformanceKeyV1(id,library,provider,codeFiles,path=>requireHeld(path).bytes.toString("utf8"),name=>requireHeld(resolve(library,name)).sha256,fileExists);
   const actual=readBoundedConformanceStampV1(recordDirectory,id,digest,declared,65536),retained=receipts.get(id);
   assert.equal(digest,retained.key);
   assert.equal(actual,retained.stamp);
   results.push({id,digest,stamp:actual});
  }
  for(const path of negative){const entry=lstatSync(path,{throwIfNoEntry:false});assert(entry===undefined||entry.isDirectory());}
  console.log(JSON.stringify({version:1,elapsedMs:performance.now()-start,sourceFiles:held.size,negativeProbes:negative.size,results}));
 }
}finally{rmSync(recordDirectory,{recursive:true});}
