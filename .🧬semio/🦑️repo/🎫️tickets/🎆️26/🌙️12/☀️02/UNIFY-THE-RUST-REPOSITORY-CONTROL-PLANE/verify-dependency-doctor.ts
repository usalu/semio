import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/📦️dependencies/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import protocol from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/📦️dependencies/🧬️schema/🔣️.json" with {type:"json"};
import factsSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🧬️schema/🔣️.json" with {type:"json"};
import {dependenciesProbeV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/📦️dependencies/🟦️.ts";
import {DOCTOR_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🟦️.ts";
import {doctorPortsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔌️ports/🟦️.ts";
import {sealConcurrentPointerV1,concurrentPointerNameV1,encodeConcurrentPointerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🟦️.ts";

const [candidate,area]=process.argv.slice(2);
assert.ok(candidate&&area);
const scratch=mkdtempSync(join(area,"dp-")),root=join(scratch,"r"),state=join(scratch,"s"),mount=join(state,"b","d","m"),now=1_730_000_000_000;
process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
const env={...process.env},context={policy:DOCTOR_POLICY_V1,known:new Set<number>(),requested:new Set<"dependencies">(["dependencies"]),libraryRoot:root,deadlineMs:Date.now()+10000};
const request={version:1,checkout:root,mount,manager:null as string|null,now};
const emit=(path:string,data:string|Uint8Array)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,data);};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const key=(text:string)=>sha(text).slice(0,20);
const gen=(text:string)=>join(mount,"j",key(text));
const file=(scope:string)=>join(mount,"pointer",concurrentPointerNameV1(scope));
const valid=new Ajv({validateFormats:false}).compile({$ref:"#/definitions/DependenciesFacts",definitions:factsSchema.definitions});
const required=(x:Awaited<ReturnType<typeof dependenciesProbeV1.read>>)=>{
 assert.ok("sections" in x,JSON.stringify(x));
 const fields=x.sections.dependencies!;
 assert.ok(valid(fields),JSON.stringify(valid.errors));
 return fields;
};
async function observe(native:boolean){
 const ports=doctorPortsV1(root,{environment:{...env,SEMIO_DOCTOR_DEPENDENCY_READER:native?candidate:undefined},signal:AbortSignal.timeout(10000),now:()=>now});
 return required(await dependenciesProbeV1.read(ports,context));
}
const run=(frame:unknown)=>Bun.spawnSync([candidate,protocol.definitions.Protocol.const.argument,JSON.stringify(frame)],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
const published=now-20_000;
try{
 mkdirSync(root,{recursive:true});
 mkdirSync(mount,{recursive:true});
 assert.deepEqual(await observe(true),await observe(false));
 let goodPointer:Uint8Array<ArrayBufferLike>=new Uint8Array(0);
 for(const row of fixture.scopes){
  const previous=row.previous?sealConcurrentPointerV1(null,row.scope,sha(row.previous),published-60000,row.bytes):null;
  const pointer=sealConcurrentPointerV1(previous,row.scope,sha(row.generation),published,row.bytes);
  const data=encodeConcurrentPointerV1(pointer);
  emit(file(row.scope),data);
  if(row.scope===".")goodPointer=data;
  if(row.previous)emit(join(gen(row.previous),"bindings.json"),"{}");
 }
 emit(join(gen("shell"),"bindings.json"),"{}");
 mkdirSync(gen("package"),{recursive:true});
 emit(join(gen("orphan"),"bindings.json"),"{}");
 const abandoned=gen("abandoned");
 mkdirSync(abandoned,{recursive:true});
 utimesSync(abandoned,now/1000-4000,now/1000-4000);
 const recent=join(root,"package.json");
 emit(recent,"{}");
 utimesSync(recent,now/1000,now/1000);
 const retained=await observe(false),native=await observe(true);
 assert.deepEqual(native,retained);
 assert.deepEqual({
  ...native,scopes:undefined,states:Object.fromEntries(native.scopes.map(item=>[item.scope,item.directory])),
  inputsNewer:Object.fromEntries(native.scopes.map(item=>[item.scope,item.inputsNewer])),
 },{...fixture.expected,scopes:undefined});
 rmSync(recent);
 const npmLock=join(root,"package-lock.json");
 emit(npmLock,"{}");
 utimesSync(npmLock,now/1000,now/1000);
 const npm=run({...request,manager:"npm"});
 assert.equal(npm.exitCode,0,Buffer.from(npm.stderr).toString());
 assert.equal(JSON.parse(Buffer.from(npm.stdout).toString()).scopes.find((row:{scope:string})=>row.scope===".").inputsNewer,"package-lock.json");
 assert.equal(JSON.parse(Buffer.from(run(request).stdout).toString()).scopes.find((row:{scope:string})=>row.scope===".").inputsNewer,null);
 emit(file("."),Buffer.from(goodPointer).toString().replace('"bytes":300','"bytes":301'));
 assert.equal(run(request).exitCode,2);
 emit(file("."),goodPointer);
 const escape=sealConcurrentPointerV1(null,"../foreign",sha("foreign"),published,1);
 emit(file("../foreign"),encodeConcurrentPointerV1(escape));
 assert.equal(run(request).exitCode,2);
 rmSync(file("../foreign"));
 if(process.platform!=="win32"){
  const original=gen("shell"),elsewhere=join(scratch,"forged");
  renameSync(original,elsewhere);
  symlinkSync(elsewhere,original,"dir");
  assert.equal(run(request).exitCode,2);
  rmSync(original);
  renameSync(elsewhere,original);
 }
 assert.equal(run({...request,manager:"unknown"}).exitCode,2);
 assert.equal(run({...request,unexpected:true}).exitCode,2);
 assert.equal(run({...request,checkout:"relative"}).exitCode,2);
 assert.equal(run(request).exitCode,0);
 const abort=new AbortController(),pidFile=join(scratch,"child.pid");
 const ports=doctorPortsV1(root,{environment:env,signal:AbortSignal.timeout(10000)});
 const stalled=ports.command(process.execPath,["-e",`import{writeFileSync}from"node:fs";writeFileSync(${JSON.stringify(pidFile)},String(process.pid));await Bun.sleep(30000)`],
  {signal:abort.signal,maximumBytes:4096});
 await Promise.race([(async()=>{
  const deadline=Date.now()+5000;
  while(!existsSync(pidFile)){if(Date.now()>deadline)throw Error("Observation child never opened");await Bun.sleep(10);}
 })(),stalled]);
 abort.abort();
 await assert.rejects(stalled);
 assert.throws(()=>process.kill(Number(readFileSync(pidFile,"utf8")),0),{code:"ESRCH"});
 console.log(JSON.stringify({candidate:createHash("sha256").update(await Bun.file(candidate).bytes()).digest("hex"),observed:native.scopes.length,assertions:"passed"}));
}finally{rmSync(scratch,{force:true,recursive:true});}
