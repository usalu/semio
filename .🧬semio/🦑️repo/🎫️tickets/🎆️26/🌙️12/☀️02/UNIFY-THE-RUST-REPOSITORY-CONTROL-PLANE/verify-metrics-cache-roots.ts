/** 📈️ Compare compiler dep-info with the actual cache root decision on two physical checkout cuts. */
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {spawnSync} from "node:child_process";
import assert from "node:assert/strict";
import {pathToFileURL} from "node:url";
import fixture from "./metrics-cache-roots.json";
const [workspace,observed,artifact,compiler]=process.argv.slice(2);
const cacheRoot=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache");
const {pathSensitiveV1}=await import(pathToFileURL(join(cacheRoot,"🧭️remap/🔍️embedding/🟦️.ts")).href);
const {localKeyV1,portableRootsV1}=await import(pathToFileURL(join(cacheRoot,"🛰️fleet/🪪️identity/🟦️.ts")).href);
const base=mkdtempSync(join(artifact,"mc-"));
const digest=(bytes:Uint8Array)=>new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const envDependency="# env-dep:CARGO_MANIFEST_DIR";
const rows=[];
try{
 for(const input of fixture.cases){
  const roots=[];
  const cuts=["0123456789ab","fedcba987654"].map((id)=>join(base,input.name,".cache","s",id));
  for(const [index,cut] of cuts.entries()){
   const sourceDir=join(cut,fixture.domain),target=join(base,"out",String(index));
   const source=join(sourceDir,fixture.source),manifest=resolve(sourceDir,fixture.manifest,"..");
   mkdirSync(manifest,{recursive:true});mkdirSync(target,{recursive:true});
   const authored=join(observed,fixture.domain);
   if(input.source===null){
    cpSync(join(authored,fixture.source),source);
    cpSync(join(authored,"🪟️windows"),join(sourceDir,"🪟️windows"),{recursive:true});
    cpSync(join(authored,"🧪️tests/🧫️fixtures/🏅️golden"),join(sourceDir,"🧪️tests/🧫️fixtures/🏅️golden"),{recursive:true});
   }else writeFileSync(source,input.source);
   const environment={...process.env,CARGO_MANIFEST_DIR:manifest,SEMIO_TEST_ARTIFACT_DIR:target};
   const compile=(test:boolean)=>{
    const stem=input.name+(test?"-test":"-release"),dep=join(target,stem+".d"),binary=join(target,stem+(process.platform==="win32"?".exe":""));
    const outputs="dep-info="+dep+(test?",link="+binary:",metadata="+join(target,stem+".rmeta"));
    const result=spawnSync(compiler,["--crate-name",input.name,"--edition=2021",source,...(test?["--test"]:["--crate-type=lib","-Copt-level=3"]),"--emit",outputs,"--remap-path-prefix="+cut+"=/source"],{encoding:"utf8",env:environment,timeout:30000,cwd:manifest});
    assert.equal(result.status,0,result.stderr||String(result.error??result.signal));
    if(test&&input.source===null){
     const result=spawnSync(binary,["--quiet"],{encoding:"utf8",env:environment,timeout:10000,cwd:manifest});
     assert.equal(result.status,0,result.stderr||String(result.error??result.signal));
     assert.match(result.stdout,/2 passed/);
    }
    const depInfo=readFileSync(dep,"utf8");
    return {manifest:depInfo.includes(envDependency),fixtures:["t0.ring","t1.ring","t2.ring","selection.tsv"].filter((file)=>depInfo.includes(file))};
   };
   const release=compile(false),test=compile(true),sensitive=pathSensitiveV1({source,manifest,cwd:manifest});
   const allowed=portableRootsV1({cwd:manifest,workspace:cut,hints:[manifest]});
   const key=localKeyV1({toolchain:"compiler-verified",normalized:[],sourceSha256:digest(readFileSync(source)),externs:[],environment:[]},allowed,sensitive);
   roots.push({release,test,sensitive:sensitive.length>0,key});
   if(!existsSync(source))throw Error(source);
  }
  rows.push({case:input.name,roots,shared:roots[0].key===roots[1].key});
 }
 console.log(JSON.stringify({rows}));
 for(const [index,row] of rows.entries()){
  const input=fixture.cases[index];
  assert.equal(row.shared,!input.releaseSensitive,row.case+" cache key");
  for(const root of row.roots){
   assert.equal(root.sensitive,input.releaseSensitive,row.case+" root sensitivity");
   assert.equal(root.test.manifest,input.testRecordsManifest,row.case+" test env-dep");
   assert.equal(root.release.manifest,input.name==="active"||input.name==="macro",row.case+" release env-dep");
   if(input.name==="metrics"){
    assert.equal(root.release.fixtures.length,0);
    assert.deepEqual(root.test.fixtures,["t0.ring","t1.ring","t2.ring","selection.tsv"]);
   }
  }
 }
}finally{rmSync(base,{recursive:true,force:true});}
