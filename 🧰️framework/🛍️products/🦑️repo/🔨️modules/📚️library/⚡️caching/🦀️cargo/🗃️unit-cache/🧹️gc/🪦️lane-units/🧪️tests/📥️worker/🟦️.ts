/** 📥️ A pass that the host kills: enters the lane, optionally finishes `count` build units (a fingerprint, an output and a lock each) and dies by SIGKILL without releasing anything.
 * @see ../🟦️.ts */
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {enterLaneV1,lanePathsV1} from "../../../../🧵️lane/🟦️.ts";

const [root,id,mode,count]=process.argv.slice(2) as [string,string,string,string];
enterLaneV1(root,id);
if(mode==="finish")for(let index=0;index<Number(count);index++){
 const path=join(lanePathsV1(root,id).base,"prototype","build","c"+index,"dead"+index);
 mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});
 writeFileSync(join(path,"fingerprint","dep-lib-c"+index),"");writeFileSync(join(path,"out","lib.rlib"),"x".repeat(4096));writeFileSync(join(path,".lock"),"");
}
process.kill(process.pid,"SIGKILL");
setInterval(()=>undefined,1000);
