/** 🔑 Claims an immutable publication epoch after every earlier owner is terminal. */
import assert from "node:assert/strict";
import {createHash,randomUUID} from "node:crypto";
import {link,lstat,open,readdir,readFile,realpath,unlink} from "node:fs/promises";
import {join,resolve} from "node:path";

type Run=Readonly<{id:string;state:string;command:string}>;
const idFormat=/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const digest=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex");
const terminal=["finished","failed","cancelled"];
type Request={directory:string;scope:string;owner:string;command:string;readRun:(id:string)=>Promise<Run>};

export async function claimIfcReleaseOwner(request:Request){
 const {scope,owner,command,readRun}=request,directory=resolve(request.directory);
 assert.equal(await realpath(directory),directory);
 assert.match(owner,idFormat);assert.match(scope,/^[a-f0-9]{64}$/u);
 const active=await readRun(owner);
 assert.ok(active.id===owner&&active.state==="running"&&active.command.includes(command));
 const epochs=(await readdir(directory)).filter(name=>/^owner-(0|[1-9]\d*)$/u.test(name)).map(name=>Number(name.slice(6))).sort((a,b)=>a-b);
 assert.ok(epochs.length<=128&&epochs.every((epoch,i)=>epoch===i));
 let previous=scope;
 for(const index of epochs){
  const path=join(directory,"owner-"+index);
  assert.ok((await lstat(path)).isFile()&&await realpath(path)===path);
  const bytes=await readFile(path),row=JSON.parse(bytes.toString("utf8"));
  assert.match(row.owner,idFormat);
  assert.deepEqual(bytes,Buffer.from(JSON.stringify({version:1,index,scope,owner:row.owner,previous})+"\n"));
  const stopped=await readRun(row.owner);
  assert.ok(stopped.id===row.owner&&stopped.command.includes(command)&&terminal.includes(stopped.state),"Publication owner remains active");
  previous=digest(bytes);
 }
 const index=epochs.length,bytes=Buffer.from(JSON.stringify({version:1,index,scope,owner,previous})+"\n");
 const scratch=join(directory,"owner-new-"+randomUUID()),target=join(directory,"owner-"+index);
 assert.ok(Buffer.byteLength(scratch)<=256&&Buffer.byteLength(target)<=256);
 const handle=await open(scratch,"wx",0o600);
 try{await handle.writeFile(bytes);await handle.sync();}finally{await handle.close();}
 try{
  try{await link(scratch,target);}catch(error){if((error as NodeJS.ErrnoException).code==="EEXIST")return;throw error;}
  if(process.platform!=="win32"){
   const directoryHandle=await open(directory,"r");
   try{await directoryHandle.sync();}finally{await directoryHandle.close();}
  }
  return {index,pin:digest(bytes)};
 }finally{await unlink(scratch);}
}
