/** 🔬️ Prints, for every entry of the sealed store, whether its newest receipt is an exact source and which paths drifted from the live tree. */
import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {sealedStoreDirectoryV1,sealedTreeDriftV1,sealedPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
const root=process.cwd(),store=sealedStoreDirectoryV1(root);
for(const name of readdirSync(store)){
 let pointer:{entry:string;digest:string;promotedAtMs?:number};try{pointer=JSON.parse(readFileSync(join(store,name,"current.json"),"utf8"));}catch{continue;}
 let receipt:any;try{receipt=JSON.parse(readFileSync(join(store,name,pointer.digest+".seal.json"),"utf8"));}catch{receipt=undefined;}
 const drift=receipt?.tree?sealedTreeDriftV1(root,receipt.tree,sealedPolicyV1):undefined;
 console.log(pointer.entry.split("/").slice(-2).join("/"),pointer.digest.slice(0,12),"exact",receipt?.exactSource,"captured",receipt?.capturedAtMs?new Date(receipt.capturedAtMs).toTimeString().slice(0,8):"-","fresh",drift?.fresh,(drift?.changed??[]).slice(0,6).join(" | "));
}
