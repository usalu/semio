/** 🛡️ Claims an immutable recovery epoch without stale-lock deletion. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {closeSync,fsyncSync,linkSync,lstatSync,mkdirSync,openSync,readFileSync,readdirSync,realpathSync,unlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

const runId=/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u,hex=/^[a-f0-9]{64}$/u;
type Run={id:string;state:string;command:string};
type Scope={directory:string;journalPin:string;qualification:string;registry:string;originalPublisher:string;current:string;readRun:(id:string)=>Promise<Run>};
type Epoch={version:1;epoch:number;owner:string;journalPin:string;qualification:string;registry:string;previous:string};
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
function syncDir(path:string){const fd=openSync(path,"r");try{fsyncSync(fd);}finally{closeSync(fd);}}
function regular(path:string){const stat=lstatSync(path);assert.ok(path.length<=256&&stat.isFile()&&!stat.isSymbolicLink());return readFileSync(path);}
async function owner(read:(id:string)=>Promise<Run>,id:string,kind:"initial"|"recovery",running:boolean){
 assert.match(id,runId);const value=await read(id);assert.equal(value.id,id);
 assert.ok(value.command.includes(kind==="initial"?"ifc-r372-qualify-publish":"ifc-r372-recovery-sidecar"));
 assert.ok(running?value.state==="running":["finished","failed","cancelled"].includes(value.state),running?"Recovery run is not active":"Previous owner remains active");
}
const bytesFor=(record:Epoch)=>Buffer.from(JSON.stringify(record)+"\n");

/** 🔒 Exactly one concurrent claimant can create the next immutable epoch. */
export async function claimR372RecoveryEpoch(scope:Scope):Promise<{epoch:number;pin:string}|undefined>{
 const dir=resolve(scope.directory);assert.equal(realpathSync(dir),dir);assert.ok(lstatSync(dir).isDirectory());
 for(const hash of [scope.journalPin,scope.registry])assert.match(hash,hex);
 assert.match(scope.qualification,runId);assert.match(scope.originalPublisher,runId);assert.match(scope.current,runId);
 const epochDir=join(dir,"epochs");try{mkdirSync(epochDir);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
 assert.ok(lstatSync(epochDir).isDirectory()&&!lstatSync(epochDir).isSymbolicLink());assert.equal(realpathSync(epochDir),epochDir);
 const names=readdirSync(epochDir),indices=names.filter(name=>/^epoch-(0|[1-9]\d*)$/u.test(name)).map(name=>Number(name.slice(6))).sort((a,b)=>a-b);
 assert.ok(indices.length<=1024&&indices.every((n,i)=>n===i),"Incomplete recovery epoch chain");
 let previous=scope.journalPin,last=scope.originalPublisher,kind:"initial"|"recovery"="initial";
 for(const index of indices){
  const bytes=regular(join(epochDir,"epoch-"+index)),row=JSON.parse(bytes.toString("utf8")) as Epoch;
  assert.deepEqual(Object.keys(row).sort(),["epoch","journalPin","owner","previous","qualification","registry","version"]);
  assert.deepEqual(row,{version:1,epoch:index,owner:row.owner,journalPin:scope.journalPin,qualification:scope.qualification,registry:scope.registry,previous});
  assert.match(row.owner,runId);assert.deepEqual(bytes,bytesFor(row));
  previous=digest(bytes);last=row.owner;kind="recovery";
 }
 await owner(scope.readRun,last,kind,false);await owner(scope.readRun,scope.current,"recovery",true);
 const row:Epoch={version:1,epoch:indices.length,owner:scope.current,journalPin:scope.journalPin,qualification:scope.qualification,registry:scope.registry,previous};
 const bytes=bytesFor(row),proposal=join(epochDir,"proposal-"+scope.current),target=join(epochDir,"epoch-"+indices.length);
 assert.ok(proposal.length<=256&&target.length<=256);
 const fd=openSync(proposal,"wx",0o600);try{writeFileSync(fd,bytes);fsyncSync(fd);}finally{closeSync(fd);}
 try{
  syncDir(epochDir);
  try{linkSync(proposal,target);}catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")return;throw error;}
  syncDir(epochDir);
  assert.deepEqual(regular(target),bytes);return{epoch:row.epoch,pin:digest(bytes)};
 }finally{unlinkSync(proposal);syncDir(epochDir);}
}
