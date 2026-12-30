import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join,relative} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {readSealedPointerV1,sealedEntryOfV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";

const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated");
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const stage=join(generated,"od"),runtime=sealedEntryOfV1(root,base+"/⌨️command/⚙️runtime/🟦️.ts");
const prior="20261229T160242980Z-37522-ak594e",published="20261229T161815367Z-75581-ybnqnx";
const reviewed="b4ffe4018cd1b2e65267d2ba2f3c8f95fa468d9285d3402902d4ab36165b1e21";
const liveLock="🧰️framework/Cargo.lock",seed="7b18f0e70c45b8431c01e4c28ad122b60b3455b0204443413c61965a7979add1";
const cancelled=new AbortController();
process.once("SIGINT",()=>cancelled.abort());
process.once("SIGTERM",()=>cancelled.abort());
const sha=(data:Uint8Array)=>new Bun.CryptoHasher("sha256").update(data).digest("hex");
const digest=async(path:string)=>sha(await readFile(path));
const toolPins=[
 ["🚉️land/🔬️gates/🦀️workspace/🟦️.ts","c1668afb7d1cf52099fb70afb53139546afea89262b033dcee113003fd8238bb"],
 ["🦀️rust-change/🌬️fanout/🟦️.ts","52373de260f54508428a5dde78c1e7c7bf5550626422635f72d4a13c6c6d8443"],
 ["🦀️rust-change/🔣️.json","877f8781589024acbe0af145a037475c0f552d99818ecf52252f9b30297241b1"],
 ["🦀️rust-change/🚦️gate/🟦️.ts","74f29353bd9a4a3710e3a30c17e7ed38a0ac5c558ab532593ff60fd43371f0f5"],
 ["🦀️rust-change/🚦️gate/🏇️hedge/🟦️.ts","ade752ad962b6b0fa80954a2fd13450cd6b8414c57fb4553a8bfeaf16170d608"],
 ["🦀️rust-change/🧬️schema/🔣️.json","a61d90bda3c1ed7a4acc6f3ab5e2016a9d746b6903699af42e6aea9c1cf9c8a7"]
] as const;
const record=async(id:string)=>JSON.parse(await readFile(join(root,".cache/f/runs",id,"run.json"),"utf8"));
const release=await record(published);
assert.equal(release.id,published);
assert.equal(release.state,"finished");
assert.equal(release.exitCode,0);
const runLog=await readFile(join(root,".cache/f/runs",published,"output.log"),"utf8");
assert(runLog.includes('"files":10,"published":true'));
assert.equal(await digest(join(stage,"stage.json")),"8fdf1cd34d80850288e26d4cbd557d4111445a9944299b34a5551bbd0a1b91f7");
assert.equal(await digest(join(generated,"nu-framework-lock-receipt.json")),reviewed);

async function readiness(){
 cancelled.signal.throwIfAborted();
 assert.equal(await digest(join(root,liveLock)),seed,"Framework lock base changed");
 const pointer=readSealedPointerV1(runtime);
 assert(pointer,"Missing active Repo runtime");
 const bytes=await readFile(runtime.snapshot(pointer.digest));
 assert.equal(sha(bytes),pointer.digest,"Runtime snapshot digest differs");
 const sealed=JSON.parse(bytes.toString("utf8")) as {files:readonly {path:string;sha256:string}[]};
 const paths=new Map(sealed.files.map(row=>[row.path,row.sha256]));
 const pending:string[]=[];
 for(const [suffix,expected] of toolPins){
  const path=base+"/"+suffix;
  assert.equal(await digest(join(root,path)),expected,path);
  if(paths.get(path)!==expected)pending.push(suffix);
 }
 return {pointer:pointer.digest,pending};
}

async function repo(args:string[],promote=false){
 const env={...process.env};
 delete env.SEMIO_RUN_ID;
 delete env.SEMIO_RUN_DIRECTORY;
 if(promote)env.SEMIO_REPO_SEAL="promote";else delete env.SEMIO_REPO_SEAL;
 const child=Bun.spawn(["repo",...args],{cwd:root,env,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:cancelled.signal});
 assert.equal(await child.exited,0,args.join(" "));
}
const [mode,...rest]=process.argv.slice(2);
assert(rest.length===0&&(mode===undefined||mode==="--dispatch"));
if(mode===undefined)console.log(JSON.stringify(await readiness()));
else{
 const claim=preparePersistentPhysicalLockV1(join(generated,"framework-wave-release.l"));
 try{
  assert(claim.tryLock("exclusive"),"A framework wave retry is already active");
  claim.verify();
  let status=await readiness();
  if(status.pending.length)console.log("Waiting for the exact tool seal before dispatching the framework lock gate.");
  while(status.pending.length){
   const running=await record(prior);
   assert.equal(running.id,prior);
   assert.equal(running.command,"repo land change status");
   if(running.state!=="running"){
    assert(["finished","failed","cancelled"].includes(running.state)&&Number.isSafeInteger(running.exitCode));
    await repo(["land","change","status"],true);
    break;
   }
   assert(Number.isSafeInteger(running.pid)&&running.pid>0);
   try{process.kill(running.pid,0);}catch(error){if((error as NodeJS.ErrnoException).code!=="ESRCH"||(await record(prior)).state==="running")throw error;}
   await delay(5000,undefined,{signal:cancelled.signal});
   status=await readiness();
  }
  status=await readiness();
  assert.deepEqual(status.pending,[],"The active Repo runtime still omits the verified tool changes");
  console.log(JSON.stringify(status));
  await repo(["tools","exec","--light","bun","--",relative(root,join(ticket,"framework-lock-nu.ts")),"--land-peer",reviewed]);
 }finally{claim.close();}
}
