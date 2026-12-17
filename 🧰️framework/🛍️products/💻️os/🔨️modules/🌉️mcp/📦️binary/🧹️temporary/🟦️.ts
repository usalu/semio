import {createHash,randomBytes} from "node:crypto";
import {createReadStream} from "node:fs";
import type {PublishedCargoExecutableReceiptV1} from "@semio-tech/process/cargo-test";
import {chmodSync,constants,copyFileSync,lstatSync,mkdtempSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import {ownProcessIdentityV1,processIdentityDeadV1,processIdentityOfV1,type ProcessIdentityV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../📦️packages/🟦️typescript/🧬️schema/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;
type Verified={receipt:PublishedCargoExecutableReceiptV1;dev:number;ino:number;size:number;mode:number;mtimeMs:number;ctimeMs:number};
type Claim="pending"|ProcessIdentityV1;
type RecordV1={version:1;owner:ProcessIdentityV1;stages:string[];claims:Claim[]};
const markerTemporaryPattern=new RegExp(policy.markerTemporaryPattern,"u"),stagePattern=new RegExp(policy.stagePattern,"u");
function safeOwnedEntriesV1(root:string,row:RecordV1):boolean{
 const entries=readdirSync(root);if(entries.length>policy.maximumEntries)return false;const allowed=new Set(row.stages.flatMap(stage=>[stage,policy.retiredStagePrefix+stage]));
 for(const name of entries){if(name===policy.marker||allowed.has(name))continue;const path=join(root,name),facts=lstatSync(path);if(markerTemporaryPattern.test(name)){if(!facts.isFile()||facts.isSymbolicLink()||facts.size>1048576)return false;}else if(stagePattern.test(name)){if(!facts.isDirectory()||facts.isSymbolicLink()||readdirSync(path).length)return false;}else return false;}
 for(const stage of row.stages){let present=0;for(const name of[stage,policy.retiredStagePrefix+stage]){const dir=join(root,name),facts=lstatSync(dir,{throwIfNoEntry:false});if(!facts)continue;if(++present>1||!facts.isDirectory()||facts.isSymbolicLink())return false;const files=readdirSync(dir);if(files.length>1||files.some(file=>{const current=lstatSync(join(dir,file));return !current.isFile()||current.isSymbolicLink();}))return false;}}
 return true;
}
/** 🧹️ Retires only marked private directories after every recorded process is proven dead. */
export function sweepMcpTemporaryOwnersV1(base:string=tmpdir(),dead:(identity:ProcessIdentityV1)=>boolean=processIdentityDeadV1):number{
 let names:string[];try{names=readdirSync(base);}catch{return 0;}if(names.length>policy.maximumEntries)return 0;let removed=0;
 for(const name of names){if(!name.startsWith(policy.rootPrefix)&&!name.startsWith(policy.retiredRootPrefix))continue;const root=join(base,name),marker=join(root,policy.marker);try{
  const info=lstatSync(root);if(!info.isDirectory()||info.isSymbolicLink()||(process.platform!=="win32"&&(info.mode&0o077)!==0))continue;
  const markerInfo=lstatSync(marker);if(!markerInfo.isFile()||markerInfo.isSymbolicLink()||markerInfo.size>1048576)continue;const bytes=readFileSync(marker),row=JSON.parse(bytes.toString("utf8")) as RecordV1;
  const markerSame=(path:string)=>{const current=lstatSync(path);return current.isFile()&&!current.isSymbolicLink()&&current.dev===markerInfo.dev&&current.ino===markerInfo.ino&&current.size===markerInfo.size&&current.mtimeMs===markerInfo.mtimeMs&&current.ctimeMs===markerInfo.ctimeMs&&readFileSync(path).equals(bytes);};
  if(validateJsonSchemaSubset(schema.definitions.Owner,row,schema).length||!dead(row.owner)||row.claims.some(claim=>claim==="pending"||!dead(claim)))continue;
  if(!safeOwnedEntriesV1(root,row)||!markerSame(marker))continue;
  const current=lstatSync(root);if(current.dev!==info.dev||current.ino!==info.ino)continue;const retired=join(base,`${policy.retiredRootPrefix}${randomBytes(8).toString("hex")}`);renameSync(root,retired);const moved=lstatSync(retired);if(!moved.isDirectory()||moved.isSymbolicLink()||moved.dev!==info.dev||moved.ino!==info.ino||!markerSame(join(retired,policy.marker))||!safeOwnedEntriesV1(retired,row))continue;rmSync(retired,{recursive:true,force:true});removed++;
 }catch{}}
 return removed;
}

/** 🧷️ Owns private executable copies and their exact child claims through settlement. */
export function createMcpTemporaryOwnerV1(base:string=tmpdir()){
 sweepMcpTemporaryOwnersV1(base);let root:string|undefined,rootDev:number|undefined,rootIno:number|undefined,closing=false;const stages=new Map<string,{name:string;dev:number;ino:number;retired:boolean;claims:Set<object>;verified?:Verified}>(),claims=new Map<object,{path:string;identity:Claim}>();const owner=ownProcessIdentityV1();
 const write=()=>{if(!root)return;const current=lstatSync(root);if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==rootDev||current.ino!==rootIno)throw Error("Actual MCP temporary root required");const value:RecordV1={version:1,owner,stages:[...stages.values()].map(row=>row.name),claims:[...claims.values()].map(row=>row.identity)};const temporary=join(root,`.owner-${randomBytes(6).toString("hex")}`);try{writeFileSync(temporary,JSON.stringify(value),{flag:"wx",mode:0o600});renameSync(temporary,join(root,policy.marker));}finally{rmSync(temporary,{force:true});}};
 const drain=()=>{for(const[path,row]of stages){if(!row.retired||row.claims.size||!root)continue;try{const dir=dirname(path),before=lstatSync(dir);if(!before.isDirectory()||before.isSymbolicLink()||before.dev!==row.dev||before.ino!==row.ino)continue;const retired=join(root,policy.retiredStagePrefix+row.name);if(lstatSync(retired,{throwIfNoEntry:false}))continue;renameSync(dir,retired);const moved=lstatSync(retired);if(!moved.isDirectory()||moved.isSymbolicLink()||moved.dev!==row.dev||moved.ino!==row.ino)continue;rmSync(retired,{recursive:true,force:true});stages.delete(path);}catch{}}write();if(closing&&root&&!claims.size&&!stages.size){const before=lstatSync(root);if(!before.isDirectory()||before.isSymbolicLink()||before.dev!==rootDev||before.ino!==rootIno)throw Error("Actual MCP temporary root required");const retired=join(base,`${policy.retiredRootPrefix}${randomBytes(8).toString("hex")}`);renameSync(root,retired);const moved=lstatSync(retired);if(!moved.isDirectory()||moved.isSymbolicLink()||moved.dev!==rootDev||moved.ino!==rootIno)throw Error("MCP temporary root changed during retirement");rmSync(retired,{recursive:true,force:true});root=undefined;}};
 return Object.freeze({
  snapshot(binary:string):string{if(closing)throw Error("Live MCP temporary owner required");if(!root){root=mkdtempSync(join(base,policy.rootPrefix));const identity=lstatSync(root);rootDev=identity.dev;rootIno=identity.ino;}const dir=mkdtempSync(join(root,policy.stagePrefix)),path=join(dir,basename(binary));const facts=lstatSync(dir);stages.set(path,{name:basename(dir),dev:facts.dev,ino:facts.ino,retired:false,claims:new Set()});try{write();copyFileSync(binary,path,constants.COPYFILE_FICLONE);chmodSync(path,statSync(binary).mode&0o777);return path;}catch(error){stages.get(path)!.retired=true;try{drain();}catch{}throw error;}},
  async snapshotVerified(binary:string,receipt:PublishedCargoExecutableReceiptV1,signal:AbortSignal):Promise<string>{
   signal.throwIfAborted();if(!receipt||Object.keys(receipt).sort().join(",")!=="bytes,digest,name,permissions,version"||receipt.version!==1||receipt.name!==basename(binary)||!/^[a-f0-9]{64}$/u.test(receipt.digest)||!Number.isSafeInteger(receipt.bytes)||receipt.bytes<1||!Number.isSafeInteger(receipt.permissions)||receipt.permissions<0||receipt.permissions>511)throw Error("Exact published executable receipt required");
   const path=this.snapshot(binary),row=stages.get(path)!;try{const before=lstatSync(path);if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1||before.size!==receipt.bytes||process.platform!=="win32"&&(before.mode&0o777)!==receipt.permissions)throw Error("Published executable copy facts differ from receipt");const hash=createHash("sha256");let size=0;for await(const chunk of createReadStream(path,{highWaterMark:65536,signal})){signal.throwIfAborted();size+=chunk.length;if(size>receipt.bytes)throw Error("Published executable copy grew");hash.update(chunk)}signal.throwIfAborted();const after=lstatSync(path);if(size!==receipt.bytes||hash.digest("hex")!==receipt.digest||before.dev!==after.dev||before.ino!==after.ino||before.size!==after.size||before.mode!==after.mode||before.mtimeMs!==after.mtimeMs||before.ctimeMs!==after.ctimeMs)throw Error("Published executable copy differs from receipt");row.verified={receipt:Object.freeze({...receipt}),dev:after.dev,ino:after.ino,size:after.size,mode:after.mode,mtimeMs:after.mtimeMs,ctimeMs:after.ctimeMs};return path;}catch(error){row.retired=true;try{drain()}catch{}throw error;}
  },
  select(path:string):void{for(const[key,row]of stages)if(key!==path)row.retired=true;drain();},
  begin(path:string):object|undefined{const row=stages.get(path);if(!row)return undefined;if(row.retired)throw Error("Retired MCP executable cannot start a child");if(row.verified){const before=lstatSync(path),v=row.verified;if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1||before.dev!==v.dev||before.ino!==v.ino||before.size!==v.size||before.mode!==v.mode||before.mtimeMs!==v.mtimeMs||before.ctimeMs!==v.ctimeMs)throw Error("Verified MCP executable copy changed");}const token=Object.freeze({});row.claims.add(token);claims.set(token,{path,identity:"pending"});try{write();}catch(error){claims.delete(token);row.claims.delete(token);throw error;}return token;},
  claimReceipt(token:object|undefined):PublishedCargoExecutableReceiptV1|undefined{if(!token)return undefined;const claim=claims.get(token);return claim?stages.get(claim.path)?.verified?.receipt:undefined;},
  spawned(token:object|undefined,pid:number|undefined):void{if(!token)return;const row=claims.get(token);if(!row)throw Error("Actual MCP child claim required");if(pid!==undefined){let identity:ProcessIdentityV1|undefined;try{identity=processIdentityOfV1(pid);}catch{}if(identity){row.identity=identity;try{write();}catch{row.identity="pending";}}}},
  settled(token:object|undefined):void{if(!token)return;const row=claims.get(token);if(!row)return;claims.delete(token);stages.get(row.path)?.claims.delete(token);drain();},
  discard():void{closing=true;for(const row of stages.values())row.retired=true;drain();},
 });
}
