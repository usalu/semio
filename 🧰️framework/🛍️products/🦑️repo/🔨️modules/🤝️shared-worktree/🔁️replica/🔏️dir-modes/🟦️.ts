import {lstat,readdir} from "node:fs/promises";
import {join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type DirModesV1=Readonly<{count:number;sample:readonly string[]}>;

const policy=schema.definitions.DirModesPolicy.const;

/** 🔏️ The findings of directory modes: those lacking a bit of the required owner bits, counted and sampled in code point order.
 * @see ./🐍️.py the independent reading of the same rule */
export function dirModeFindingsV1(rows:readonly Readonly<{path:string;mode:number}>[]):DirModesV1{
 const bad=rows.filter(row=>(row.mode&policy.requiredOwnerBits)!==policy.requiredOwnerBits).map(row=>row.path).sort((a,b)=>a<b?-1:a>b?1:0);
 return {count:bad.length,sample:bad.slice(0,policy.sampleMaximum)};
}

/** 🔏️ Audits the directory modes of a worktree, bounded by `directoryMaximum`; an unreadable directory is itself a finding. Never throws.
 * @see ../🛬️materialise/🟦️.ts where a directory that took a file mode was the cause */
export async function auditDirModesV1(worktree:string,signal?:AbortSignal):Promise<DirModesV1>{
 const rows:{path:string;mode:number}[]=[],queue:string[]=[""];
 while(queue.length>0&&rows.length<policy.directoryMaximum&&signal?.aborted!==true){
  const relative=queue.shift()!,info=await lstat(join(worktree,relative)).catch(()=>undefined);
  if(info===undefined||!info.isDirectory())continue;
  rows.push({path:relative===""?".":relative,mode:info.mode&0o7777});
  const names=await readdir(join(worktree,relative)).catch(()=>[] as string[]);
  for(const name of names)if(!(policy.skip as readonly string[]).includes(name))queue.push(relative===""?name:`${relative}/${name}`);
 }
 return dirModeFindingsV1(rows);
}
