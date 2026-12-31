import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { lstat, mkdir, open, realpath, rm } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { rawBrowserExportOwnerV1 } from "../🧬️raw/🟦️.ts";

type Artifact = { path: string; owner: string; files: readonly string[]; control: { signal: AbortSignal }; recheck(): Promise<void> };
type Reader = <T>(run: (artifact: Artifact) => Promise<T>) => Promise<T>;
type Row = { path: string; size: number; sha256: string };
const inside = (parent: string, child: string) => { const name=relative(parent,child); return !!name && name!==".." && !name.startsWith(".."+sep) && !isAbsolute(name); };
const order = (a: string,b: string) => Buffer.from(a).compare(Buffer.from(b));
const valid = (path: string) => path.length>0 && path.length<=256 && !path.includes("\\") && !path.includes("\0") && !isAbsolute(path) && path.split("/").every(part=>part!=="" && part!=="." && part!=="..");

/** 📤️ Exports only declared bytes while the original artifact reader remains held. */
export async function exportRawViteArtifactV1(workspace:string, source:string, output:string, product:string, reader:Reader, signal:AbortSignal) {
 const owner = rawBrowserExportOwnerV1(product);
 if (!owner) throw Error("Unknown raw browser export product");
 const root=resolve(workspace), input=resolve(source), target=resolve(output), receiptPath=target+".json", parent=dirname(target);
 if(target.length>251||!inside(root,input)||!inside(root,target)||input===target||inside(input,target)||inside(target,input)||receiptPath===input||inside(input,receiptPath)||inside(receiptPath,input))throw Error("Separate workspace source and raw export required");
 const physicalRoot=await realpath(root), physicalParent=await realpath(parent);
 if(parent!==root && !inside(physicalRoot,physicalParent))throw Error("Raw export parent escapes workspace");
 let current=root;
 for(const component of relative(root,parent).split(sep).filter(Boolean)){current=join(current,component);const stat=await lstat(current);if(!stat.isDirectory()||stat.isSymbolicLink())throw Error("Raw export parent must be physical");}
 const parentIdentity=await lstat(parent);
 const sameParent=async()=>{const info=await lstat(parent).catch(()=>null);return !!info&&info.isDirectory()&&!info.isSymbolicLink()&&info.dev===parentIdentity.dev&&info.ino===parentIdentity.ino&&await realpath(parent)===physicalParent;};
 let created=false, receiptCreated=false, identity:Awaited<ReturnType<typeof lstat>>|undefined;
 try {
  signal.throwIfAborted(); await mkdir(target); created=true; identity=await lstat(target);
  const files=await reader(async artifact=>{
   if(resolve(artifact.path)!==input||artifact.owner!==owner)throw Error("Original " + product + " Vite reader required");
   artifact.control.signal.throwIfAborted(); await artifact.recheck();
   const names=[...artifact.files].sort(order);
   if(!names.length||names.some((name,i)=>!valid(name)||(i>0&&name===names[i-1])))throw Error("Invalid declared artifact paths");
   const rows:Row[]=[];
   for(const name of names){
    signal.throwIfAborted();artifact.control.signal.throwIfAborted();const inputFile=join(input,...name.split("/")),targetFile=join(target,...name.split("/"));
    if(targetFile.length>256)throw Error("Raw export path limit exceeded");
    let sourceDir=input;for(const part of name.split("/").slice(0,-1)){sourceDir=join(sourceDir,part);const stat=await lstat(sourceDir);if(!stat.isDirectory()||stat.isSymbolicLink())throw Error("Artifact directory is not physical");}
    const before=await lstat(inputFile);if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1)throw Error("Artifact file is not regular");
    await mkdir(dirname(targetFile),{recursive:true});const from=await open(inputFile,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
    try {const stat=await from.stat();if(!stat.isFile()||stat.dev!==before.dev||stat.ino!==before.ino||stat.size!==before.size)throw Error("Artifact file changed");
     const to=await open(targetFile,"wx");try {const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(65536);let size=0;for(;;){signal.throwIfAborted();artifact.control.signal.throwIfAborted();const {bytesRead}=await from.read(buffer,0,buffer.length,null);if(!bytesRead)break;if(size+bytesRead>before.size)throw Error("Artifact file grew");hash.update(buffer.subarray(0,bytesRead));let offset=0;while(offset<bytesRead){const {bytesWritten}=await to.write(buffer,offset,bytesRead-offset);if(!bytesWritten)throw Error("Raw export write stalled");offset+=bytesWritten;}size+=bytesRead;}const after=await from.stat();if(size!==before.size||after.dev!==before.dev||after.ino!==before.ino||after.size!==before.size||after.mtimeMs!==before.mtimeMs)throw Error("Artifact file changed");rows.push({path:name,size,sha256:hash.digest("hex")});}finally{await to.close();}
    }finally{await from.close();}
   }
   await artifact.recheck();return rows;
  });
  signal.throwIfAborted();const finalIdentity=await lstat(target);if(!await sameParent()||!identity||!finalIdentity.isDirectory()||finalIdentity.isSymbolicLink()||finalIdentity.dev!==identity.dev||finalIdentity.ino!==identity.ino)throw Error("Raw export location changed");const value={schema:"semio.browser-raw-export.v1" as const,product,source:input,output:target,owner,files};
  const file=await open(receiptPath,"wx");receiptCreated=true;try{await file.writeFile(JSON.stringify(value)+"\n");}finally{await file.close();}return value;
 }catch(error){
  if(receiptCreated&&await sameParent())await rm(receiptPath,{force:true});
  if(created&&identity&&await sameParent()){const now=await lstat(target).catch(()=>null);if(now&&now.isDirectory()&&!now.isSymbolicLink()&&now.dev===identity.dev&&now.ino===identity.ino)await rm(target,{recursive:true,force:true});}
  throw error;
 }
}
