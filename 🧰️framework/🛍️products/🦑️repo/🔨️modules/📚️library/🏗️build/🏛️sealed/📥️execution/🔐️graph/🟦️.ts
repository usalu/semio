import{createHash}from"node:crypto";
import{closeSync,constants,fstatSync,lstatSync,openSync,readSync}from"node:fs";
import{dirname,isAbsolute,join,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{repositoryCommandKernelKeyV1}from"../../../⌨️command/🧭️selection/🟦️.ts";

/** 🧭️ The graph client and planning entry images shared by preflight and the actual nested task dispatch. */
export const capturedGraphRootsV1=():readonly string[]=>[repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../🏡️resident/🚪️client/🛰️plan/🟨️.mjs",import.meta.url))),repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../🧭️invocation/🛰️plan/🟦️.ts",import.meta.url)))];

type ImageV1=Readonly<{path:string;sha256:string;imports:Readonly<Record<string,string>>}>;
/** 🔐️ Compares every captured image reachable from the graph entry with the held workspace before execution. */
export async function verifyGraphClosureV1(files:readonly ImageV1[],roots:readonly string[],digest:(path:string)=>Promise<string|undefined>,check:()=>void):Promise<void>{
 const images=new Map(files.map(row=>[row.path,row]));if(images.size!==files.length||roots.length===0)throw Error("Distinct captured graph images required");
 const pending=[...roots],seen=new Set<string>();
 while(pending.length){check();const path=pending.pop()!;if(seen.has(path))continue;const row=images.get(path);if(!row||!path||isAbsolute(path)||/[\\:\0]/u.test(path)||path.split("/").some(part=>!part||part==="."||part==="..")||!/^[a-f0-9]{64}$/u.test(row.sha256))throw Error("Complete captured graph closure required: "+path);
  seen.add(path);if(await digest(path)!==row.sha256)throw Error("Held workspace differs from captured graph implementation: "+path);
  for(const target of Object.values(row.imports))if(!target.startsWith("installed:"))pending.push(target);
  if(seen.size%64===0){await new Promise<void>(resolve=>setTimeout(resolve,0));check();}
 }
}
/** 📖️ Hashes a bounded workspace file through a physical descriptor instead of the captured loader. */
export async function physicalGraphDigestV1(root:string,path:string,maximum:number):Promise<string|undefined>{
 const target=join(root,path),base=resolve(root);if(target.length>256)return undefined;let fd:number|undefined;try{
  const parents=[];for(let current=dirname(target);;current=dirname(current)){const row=lstatSync(current,{bigint:true});if(!row.isDirectory()||row.isSymbolicLink())return undefined;parents.push({path:current,dev:row.dev,ino:row.ino});if(current===base)break;if(dirname(current)===current)return undefined;}
  fd=openSync(target,constants.O_RDONLY|(constants.O_NOFOLLOW??0));const before=fstatSync(fd,{bigint:true});if(!before.isFile()||before.size>BigInt(maximum))return undefined;const hash=createHash("sha256"),buffer=Buffer.alloc(65536);let offset=0;while(offset<Number(before.size)){const count=readSync(fd,buffer,0,Math.min(buffer.length,Number(before.size)-offset),offset);if(!count)return undefined;hash.update(buffer.subarray(0,count));offset+=count;}const after=fstatSync(fd,{bigint:true}),named=lstatSync(target,{bigint:true});if(named.isSymbolicLink()||["dev","ino","size","mtimeNs","ctimeNs"].some(key=>before[key as keyof typeof before]!==after[key as keyof typeof after]||before[key as keyof typeof before]!==named[key as keyof typeof named]))return undefined;for(const parent of parents){const row=lstatSync(parent.path,{bigint:true});if(!row.isDirectory()||row.isSymbolicLink()||row.dev!==parent.dev||row.ino!==parent.ino)return undefined;}return hash.digest("hex");
 }catch{return undefined;}finally{if(fd!==undefined)closeSync(fd);}
}
