/** 🧷️ One fingerprint of what the sealed implementation is built from, as it stands now: the size and modification time of every file of the current receipts and of `also` (the file a failed run missed, so its arrival changes the fingerprint). Cheap (one `stat` per file); `undefined` when nothing is sealed yet, so the caller then never waits.
 * @see ../../../../../🏛️sealed/🟦️.ts */
import {createHash} from "node:crypto";
import {statSync} from "node:fs";
import {resolve} from "node:path";
import {partitionEntryKeysV1} from "../../../../../🏛️sealed/📍️establish/🟦️.ts";
import {readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1} from "../../../../../🏛️sealed/🟦️.ts";

export function sealedInputsFingerprintV1(root:string,also:readonly string[]=[],entries?:Readonly<{door:string;kernels:readonly string[]}>):string|undefined{
 try{
  const{door,kernels}=entries??partitionEntryKeysV1(),files=new Set<string>();
  for(const entry of[door,...kernels]){
   const store=sealedEntryOfV1(root,entry),pointer=readSealedPointerV1(store);
   for(const[path] of pointer===undefined?[]:readSealedReceiptV1(store,pointer.digest)?.tree?.files??[])files.add(path);
  }
  if(files.size===0)return undefined;
  for(const path of also)files.add(path);
  const hash=createHash("sha256");
  for(const path of[...files].sort()){
   let stamp="-";
   try{const row=statSync(resolve(root,path));stamp=`${row.size}:${row.mtimeMs}`;}catch{}
   hash.update(`${path}\0${stamp}\n`);
  }
  return hash.digest("hex");
 }catch{return undefined;}
}
