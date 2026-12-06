import assert from "node:assert/strict";
import {mkdir,mkdtemp,readFile,rename,rm,symlink,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const [candidate,scratch,ajvModule,mode]=process.argv.slice(2);
const batched=mode==="batched";
const tree=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const journal=join(tree,"🤝️shared-worktree/📒️journal");
const json=async path=>JSON.parse(await readFile(path,"utf8"));
const contract=await json(join(tree,"📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json"));
const journalContract=await json(join(journal,"🧬️schema/🔣️.json"));
const {readCurrentHeadV1}=await import(pathToFileURL(join(journal,"🟦️.ts")).href);
const {default:Ajv}=await import(pathToFileURL(ajvModule).href);
const ajv=new Ajv({strict:true});
const definitions=Object.fromEntries(["Head","Count","Hlc"].map(key=>[key,journalContract.definitions[key]]));
ajv.addSchema({$id:journalContract.$id,definitions});
const validRequest=ajv.compile(contract.definitions.NativeReplicaHeadRequest);
const validReading=ajv.compile(contract.definitions.NativeReplicaHeadReading);
const suite=await json(new URL("./fleet-published-heads-cases.json",import.meta.url));
const root=await mkdtemp(join(scratch,"heads-"));
const argv=[candidate,"--read-fleet",batched?"workers":"replica-heads",root,"1760000000000",...batched?["--published-heads"]:[]];
const call=async input=>{
 const child=Bun.spawn(argv,{stdin:new Blob([input]),stdout:"pipe",stderr:"pipe"});
 const [status,out,err]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 const raw=out.trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
 const frames=raw.filter(frame=>["heads","declined","complete"].includes(frame.type));
 for(const frame of frames)assert.ok(validReading(frame),JSON.stringify(validReading.errors));
 if(batched)assert.ok(raw.some(frame=>frame.type==="readiness"&&frame.complete===true),out);
 return {status,frames,err};
};
const readHead=origin=>readCurrentHeadV1(root,origin);
const origins=join(root,"v1","origins"),hints=join(root,"v1","heads");
const started=performance.now();
try {
 let cases=0;
 for(const row of suite.cases){
  if(process.platform==="win32"&&Object.values(row.files).some(({kind})=>kind==="symlink"||kind==="fifo"))continue;
  await rm(origins,{force:true,recursive:true});
  await mkdir(origins,{recursive:true});
  await mkdir(hints,{recursive:true});
  await writeFile(join(hints,"a_99_999_99_1760000000000-000001-a"),"");
  for(const [origin,{kind}] of Object.entries(row.files)){
   const path=join(origins,origin,"head.json"),heading={...suite.head,hlc:suite.head.hlc.replace(/-a$/, "-" + origin)};
   await mkdir(dirname(path),{recursive:true});
   if(kind==="symlink"){const target=join(root,"valid-noncanonical-head.json");await writeFile(target,JSON.stringify(heading));await symlink(target,path);}
   else if(kind==="fifo"){assert.equal(Bun.spawnSync(["/usr/bin/mkfifo",path]).exitCode,0);}
   else await writeFile(path,kind==="broken"?"{":kind==="large"?" ".repeat(journalContract.definitions.CurrentHeadPolicy.const.maximumBytes+1):JSON.stringify(kind==="extra"?{...heading,extra:true}:heading));
  }
  assert.equal(!!validRequest(row.request),row.invalid!==true);
  const result=await call(JSON.stringify(row.request));
  if(row.invalid===true)assert.deepEqual({status:result.status,frames:result.frames},{status:1,frames:[{type:"complete",complete:false}]});
  else if(row.declined===true){
   await assert.rejects(readHead(row.request[0]));
   assert.deepEqual({status:result.status,frames:result.frames},{status:0,frames:[{type:"declined"},{type:"complete",complete:true}]});
  }else{
   const expected=Object.fromEntries(await Promise.all(row.observed.map(async key=>[key,await readHead(key)])));
   assert.deepEqual(Object.keys(expected).sort(),[...row.observed].sort());
   for(const origin of row.request.filter(origin=>!Object.hasOwn(expected,origin)))assert.equal(await readHead(origin),undefined);
   assert.deepEqual({status:result.status,frames:result.frames},{status:0,frames:[{type:"heads",heads:expected},{type:"complete",complete:true}]});
  }
  cases++;
 }
 await rm(origins,{force:true,recursive:true});
 const path=join(origins,"a","head.json");
 await mkdir(dirname(path),{recursive:true});
 await writeFile(path,JSON.stringify(suite.head));
 const previous=await call('["a"]');
 await writeFile(join(root,"replacement"),JSON.stringify({...suite.head,events:suite.head.events+1}));
 await rename(join(root,"replacement"),path);
 const changed=await call('["a"]');
 assert.equal(previous.frames[0].heads.a.events,suite.head.events);
 assert.deepEqual(changed.frames[0].heads.a,await readHead("a"));
 assert.equal(changed.frames[0].heads.a.events,suite.head.events+1);
 assert.equal((await call(" "+" ".repeat(contract.definitions.NativeReplicaHeadPolicy.const.maximumInputBytes))).status,1);
 const clock=performance.now();
 const blocked=Bun.spawn(argv,{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
 const blockedOutput=new Response(blocked.stdout).text();
 assert.equal(await blocked.exited,124);
 assert.ok(performance.now()-clock<7500);
 if(batched){
  const frames=(await blockedOutput).trim().split("\n").map(line=>JSON.parse(line));
  assert.ok(frames.some(frame=>frame.type==="readiness"&&frame.complete===true)," readiness still publishes before request EOF");
  assert.ok(!frames.some(frame=>frame.type==="heads"||frame.type==="complete"),"no invented result or terminal success");
 }else assert.equal(await blockedOutput,"");
 const aborted=Bun.spawn(argv,{stdin:"pipe",stdout:"pipe",stderr:"pipe"});
 const abortAt=performance.now();
 aborted.kill("SIGKILL");
 assert.notEqual(await aborted.exited,0);
 assert.ok(performance.now()-abortAt<5000);
 console.log(JSON.stringify({cases,batched,controlled:"replacement, oversized request, blocked input watchdog, aborted child",milliseconds:performance.now()-started}));
} finally {
 await rm(root,{force:true,recursive:true});
}
