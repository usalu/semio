import {existsSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {putCasFileSyncV1,restoreCasObjectSyncV1} from "../🟦️.ts";

/** 👯️ One of several processes that store, restore and evict the same objects at once: prints how many restores were served, missed and wrong. */
const [root,sources,scratch,role]=process.argv.slice(2) as [string,string,string,string],served={exact:0,missed:0,wrong:0};
for(let round=0;round<6;round++)for(const name of readdirSync(sources)){
 const {hash}=putCasFileSyncV1(root,join(sources,name),undefined,()=>false),target=join(scratch,role+"-"+round+"-"+name);
 if(role==="evict"&&round%2===1){rmSync(join(root,"v1","o",hash.slice(0,2),hash.slice(2)+".z"),{force:true});continue;}
 if(!restoreCasObjectSyncV1(root,hash,target)){served.missed++;if(existsSync(target))served.wrong++;continue;}
 if(createHash("sha256").update(readFileSync(target)).digest("hex")===hash)served.exact++;else served.wrong++;
}
console.log(JSON.stringify(served));
