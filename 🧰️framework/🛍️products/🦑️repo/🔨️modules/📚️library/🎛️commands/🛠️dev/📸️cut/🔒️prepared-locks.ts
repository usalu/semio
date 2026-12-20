import{createHash}from"node:crypto";
import{lstat,readFile}from"node:fs/promises";
import{join,resolve}from"node:path";
import{concurrentEditV1}from"../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import type{CheckoutSettlerV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";

/** 🔒️ Preserves the exact locks of a held Cargo preparation while settling all other staged workspaces. */
export function protectPreparedCargoLocksV1(rows:readonly Readonly<{path:string;sha256:string}>[],settle:CheckoutSettlerV1,workspace:string):CheckoutSettlerV1{
 const held=new Map<string,string>();
 for(const row of rows){if(!/^(?:[^/\\]+\/)*Cargo\.lock$/u.test(row.path)||row.path.split("/").some(part=>part==="."||part==="..")||!/^[a-f0-9]{64}$/u.test(row.sha256)||held.has(row.path)&&held.get(row.path)!==row.sha256)throw Error("Exact held Cargo locks required");held.set(row.path,row.sha256);}
 return async input=>{
  const check=async()=>{for(const[path,digest]of held){input.signal.throwIfAborted();if(!input.files.includes(path))throw Error("Held Cargo lock missing from source cut: "+path);const file=join(input.stage,path),facts=await lstat(file);if(!facts.isFile()||facts.isSymbolicLink())throw Error("Ordinary staged Cargo lock required: "+path);const staged=createHash("sha256").update(await readFile(file)).digest("hex");if(staged!==digest){const original=join(resolve(workspace),path),before=await lstat(original,{bigint:true});if(!before.isFile()||before.isSymbolicLink())throw Error("Ordinary original Cargo lock required: "+path);const live=createHash("sha256").update(await readFile(original)).digest("hex"),after=await lstat(original,{bigint:true}),stamp=(row:typeof before)=>[row.dev,row.ino,row.size,row.mtimeNs,row.ctimeNs].join(":"),detail="Held Cargo lock moved: expected="+digest+" staged="+staged+" live="+live;if(stamp(before)!==stamp(after)||live!==digest)throw concurrentEditV1("bytes",original,detail,"build");throw Error("Held Cargo lock differs from source cut: "+path+" expected="+digest+" staged="+staged+" live="+live);}}};
  await check();const changed=await settle({...input,protectedLocks:[...new Set([...(input.protectedLocks??[]),...held.keys()])]});if(changed.some(path=>held.has(path)))throw Error("Held Cargo lock was settled");await check();return changed;
 };
}
