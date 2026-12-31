import assert from "node:assert/strict";
import { constants } from "node:fs";
import { lstat,open,realpath } from "node:fs/promises";
import { isAbsolute,join,relative,resolve,sep } from "node:path";
import { createHash } from "node:crypto";

type Input=Readonly<{path:string;kind:"file"|"directory"|"missing";bytes:Uint8Array}>;
type Plan=Readonly<{plans:readonly Readonly<{plan:Readonly<{sources:readonly Input[]}>}>[]}>;

/** 🔐 Compares the native observed dependency recipe inputs with the authenticated candidate snapshot. */
export async function verifyBimDependencyInputPlanV1(workspace:string,source:string,plan:Plan,signal:AbortSignal):Promise<void>{
 const root=await realpath(workspace),held=await realpath(source),seen=new Map<string,string>();
 assert.ok(root===workspace&&held===source&&Array.isArray(plan.plans)&&plan.plans.length,"Physical candidate roots and complete dependency input plan required");
 const within=(base:string,path:string)=>{const part=relative(base,path);return part===""||part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part);};
 for(const row of plan.plans)for(const input of row.plan.sources){
  signal.throwIfAborted();const path=input.path;
  assert.ok(isAbsolute(path)&&resolve(path)===path&&["file","directory","missing"].includes(input.kind)&&input.bytes instanceof Uint8Array&&input.bytes.byteLength<=8388608,"Bounded native dependency input required");
  if(!within(root,path)){assert.ok(input.kind==="directory"&&within(path,root),"Dependency input outside candidate");continue;}
  const token=JSON.stringify([input.kind,createHash("sha256").update(input.bytes).digest("hex")]),previous=seen.get(path);
  if(previous!==undefined){assert.equal(previous,token,"Conflicting native dependency input");continue;}seen.set(path,token);
  const target=join(held,relative(root,path));let info;
  try{info=await lstat(target,{bigint:true});}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
  if(input.kind==="missing"){assert.ok(!info,"Unexpected candidate dependency input");continue;}
  assert.ok(info&&!info.isSymbolicLink()&&await realpath(target)===target,"Physical candidate dependency input required");
  if(input.kind==="directory"){assert.ok(info.isDirectory(),"Candidate dependency input kind differs");continue;}
  assert.ok(info.isFile()&&info.size===BigInt(input.bytes.byteLength),"Candidate dependency input size differs");
  const file=await open(target,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
  try{
   const before=await file.stat({bigint:true});assert.ok(before.dev===info.dev&&before.ino===info.ino&&before.size===info.size,"Candidate dependency input changed");
   const bytes=Buffer.alloc(input.bytes.byteLength);let offset=0;
   while(offset<bytes.length){signal.throwIfAborted();const read=await file.read(bytes,offset,bytes.length-offset,offset);assert.ok(read.bytesRead>0,"Candidate dependency input truncated");offset+=read.bytesRead;}
   const after=await file.stat({bigint:true});assert.ok(before.dev===after.dev&&before.ino===after.ino&&before.size===after.size&&before.mtimeNs===after.mtimeNs&&before.ctimeNs===after.ctimeNs&&bytes.equals(Buffer.from(input.bytes)),"Candidate dependency input changed");
  }finally{await file.close();}
 }
 assert.ok(seen.size>0,"Nonempty candidate dependency inputs required");
}
