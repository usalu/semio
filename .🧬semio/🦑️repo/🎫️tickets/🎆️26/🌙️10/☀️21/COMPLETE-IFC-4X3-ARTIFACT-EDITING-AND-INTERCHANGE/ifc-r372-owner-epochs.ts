/** 🔐 Durable immutable ownership epochs for the revised R372 publisher. */
import assert from "node:assert/strict";
import {createHash,randomUUID} from "node:crypto";
import {closeSync,fsyncSync,linkSync,lstatSync,mkdirSync,openSync,readFileSync,readdirSync,realpathSync,unlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
type Run={id:string;state:string;command:string};
type Scope={directory:string;qualification:string;registry:string;plan:string;implementation:string;current:string;repairedGenesis?:{owner:string;implementation:string};readRun:(id:string)=>Promise<Run>};
const runId=/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u,hex=/^[a-f0-9]{64}$/u;
const hash=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
function sync(path:string){const fd=openSync(path,"r");try{fsyncSync(fd);}finally{closeSync(fd);}}
/** 🧷 Claims the next epoch only after authenticating the complete previous chain. */
export async function claimR372Owner(scope:Scope){
 const dir=resolve(scope.directory);assert.equal(realpathSync(dir),dir);assert.ok(lstatSync(dir).isDirectory());
 for(const value of [scope.registry,scope.plan,scope.implementation])assert.match(value,hex);
 assert.match(scope.qualification,runId);assert.match(scope.current,runId);
 const folder=join(dir,"owner-epochs");try{mkdirSync(folder);}catch(e){if((e as NodeJS.ErrnoException).code!=="EEXIST")throw e;}
 assert.ok(lstatSync(folder).isDirectory()&&!lstatSync(folder).isSymbolicLink());assert.equal(realpathSync(folder),folder);sync(dir);
 const indices=readdirSync(folder).filter(n=>/^epoch-(0|[1-9]\d*)$/u.test(n)).map(n=>Number(n.slice(6))).sort((a,b)=>a-b);
 assert.ok(indices.length<=1024&&indices.every((n,i)=>n===i),"Incomplete owner chain");
 let previous=scope.implementation,last:string|undefined,initialOwner:string|undefined;
 for(const i of indices){const path=join(folder,"epoch-"+i),stat=lstatSync(path);assert.ok(stat.isFile()&&!stat.isSymbolicLink());const bytes=readFileSync(path),row=JSON.parse(bytes.toString("utf8"));
  const repair=scope.repairedGenesis;
  const repaired=i===0&&repair?.owner===row.owner&&repair?.implementation===row.implementation;
  const code=repaired?repair!.implementation:scope.implementation;
  assert.match(code,hex);
  assert.deepEqual(row,{version:1,epoch:i,owner:row.owner,qualification:scope.qualification,registry:scope.registry,plan:scope.plan,implementation:code,previous:i===0?code:previous});assert.match(row.owner,runId);assert.deepEqual(bytes,Buffer.from(JSON.stringify(row)+"\n"));
  const run=await scope.readRun(row.owner);assert.equal(run.id,row.owner);assert.ok(run.command.includes("ifc-r372-revised-publisher"));assert.ok(["finished","failed","cancelled"].includes(run.state),"Previous owner remains active");previous=hash(bytes);last=row.owner;initialOwner??=row.owner;
 }
 const current=await scope.readRun(scope.current);assert.equal(current.id,scope.current);assert.equal(current.state,"running");assert.ok(current.command.includes("ifc-r372-revised-publisher"));assert.notEqual(scope.current,last);
 const row={version:1,epoch:indices.length,owner:scope.current,qualification:scope.qualification,registry:scope.registry,plan:scope.plan,implementation:scope.implementation,previous};const bytes=Buffer.from(JSON.stringify(row)+"\n");
 const proposal=join(folder,"proposal-"+randomUUID()),target=join(folder,"epoch-"+indices.length);assert.ok(proposal.length<=256&&target.length<=256);
 const fd=openSync(proposal,"wx",0o600);try{writeFileSync(fd,bytes);fsyncSync(fd);}finally{closeSync(fd);}
 try{sync(folder);try{linkSync(proposal,target);}catch(e){if((e as NodeJS.ErrnoException).code==="EEXIST")return;throw e;}sync(folder);assert.deepEqual(readFileSync(target),bytes);return{epoch:row.epoch,pin:hash(bytes),initialOwner:initialOwner??scope.current};}finally{unlinkSync(proposal);sync(folder);}
}
