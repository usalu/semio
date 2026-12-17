import {readdir} from "node:fs/promises";
import {join} from "node:path";
/** 🧹️ Defers displaced leaves without an issued guarded remover. */
export async function sweepDisplaced(directory:string,unlinkOwnedLeafV1?:(path:string)=>Promise<void>):Promise<void>{
 if(unlinkOwnedLeafV1===undefined)return;
 for(const name of await readdir(directory).catch(()=>[] as string[])){
  if(!name.startsWith("displaced-"))continue;
  await unlinkOwnedLeafV1(join(directory,name)).catch(()=>{});
 }
}
