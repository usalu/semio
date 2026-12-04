/** 🧭 Checks the authored dashboard command against the real fleet command parser. */
import {readFile,mkdtemp,mkdir,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {spawnSync} from "node:child_process";

const root=process.cwd();
const source="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🟦️.ts";
const {remoteRunArgumentsV1,nativeDashboardArgumentsV1,runFleetRunCliV1}=await import(pathToFileURL(resolve(root,source)).href);
const project=JSON.parse(await readFile(resolve(root,"📋️project.json"),"utf8"));
const declaration=project.metadata.semio.dashboard.tools.find(tool=>tool.id==="fleet-test-worker");
const fixture=JSON.parse(await readFile(new URL("./dashboard-fleet-acceptance.json",import.meta.url),"utf8"));
const native=process.env.SEMIO_NATIVE_FLEET_ARGUMENTS_EXECUTABLE;
if(native){
 const vectors=JSON.parse(await readFile(resolve(root,source.replace("🟦️.ts","🧪️tests/native-arguments.json")),"utf8"));
 for(const row of vectors.cases){
  const child=spawnSync(native,["--read-fleet-arguments-v1"],{input:JSON.stringify(row.args),encoding:"utf8",timeout:10000});
  if(row.result===null){if(child.status!==75||child.stdout!=="")throw Error("native refusal differs: "+JSON.stringify(row.args));}
  else{
   const actual=child.status===0?JSON.parse(child.stdout):undefined;
   if(!actual||actual.version!==row.result.version||actual.worker!==row.result.worker||actual.path!==row.result.path||Object.keys(actual).length!==3)throw Error("native result differs: "+JSON.stringify(row.args));
   const parsed=await nativeDashboardArgumentsV1(row.args,{SEMIO_FLEET_NATIVE_READER:native});
   if(parsed?.target.kind!=="worker"||parsed.target.name!==row.result.worker||JSON.stringify(parsed.arguments.paths)!==JSON.stringify([row.result.path]))throw Error("native bridge differs");
  }
 }
 const stop=new AbortController();stop.abort();
 if(await nativeDashboardArgumentsV1(vectors.cases[0].args,{SEMIO_FLEET_NATIVE_READER:native},stop.signal)!==undefined)throw Error("cancelled worker returned a result");
 console.log("PASS native worker and launcher-bound adapter vectors");
}
let failures=0;
for(const row of fixture.cases){
 const words=[...declaration.command.map(word=>word.replace("{worker}",row.worker)),row.file];
 try{
  if(words[0]!=="repo"||words[1]!=="fleet")throw Error("authored fleet entry changed");
  const parsed=remoteRunArgumentsV1(words.slice(2));
  if(parsed.id!=="test-file"||parsed.target.kind!=="worker"||parsed.target.name!==row.worker||JSON.stringify(parsed.arguments.paths)!==JSON.stringify([row.file]))throw Error("worker or literal path changed: "+JSON.stringify(parsed));
  console.log("PASS",row.id);
 }catch(error){failures++;console.error("FAIL",row.id,String(error));}
}
if(failures)process.exitCode=1;
if(!failures){
 const row=fixture.cases[0],scratch=await mkdtemp(fileURLToPath(new URL("./🗑️generated/fleet-route-",import.meta.url)));
 try{
  const file=join(scratch,row.file);await mkdir(dirname(file),{recursive:true});await writeFile(file,"");
  let selected,request;const output=[];
  const ports={scratch,registry:join(scratch,"registry"),progress:()=>{},ports:{
   replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
   candidates:async()=>[{origin:row.worker},{origin:"worker-b"}],
   openSession:async worker=>{selected=worker;return {endpoint:"http://fixture.invalid",content:{},instance:"main",token:undefined,executionToken:undefined,workspace:undefined};},
   ship:async({spec})=>{request=JSON.parse(await readFile(spec.files.values().next().value,"utf8"));return {declined:"unavailable",detail:"fixture"};}
  }};
  const words=[...declaration.command.map(word=>word.replace("{worker}",row.worker)),row.file];
  const status=await runFleetRunCliV1(scratch,words.slice(2),{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1",...native?{SEMIO_FLEET_NATIVE_READER:native}:{}},line=>output.push(line),ports);
  if(status!==2||!request)throw Error("Expected request delivery and fixture refusal: "+JSON.stringify({status,selected,output}));
  if(request.target.kind!=="worker"||request.target.name!==row.worker||request.operation.id!=="test-file"||JSON.stringify(request.operation.arguments.paths)!==JSON.stringify([row.file]))throw Error("Staged request changed selected worker or file");
  console.log("PASS headless worker request and fixture refusal");
 }finally{await rm(scratch,{recursive:true,force:true});}
}
