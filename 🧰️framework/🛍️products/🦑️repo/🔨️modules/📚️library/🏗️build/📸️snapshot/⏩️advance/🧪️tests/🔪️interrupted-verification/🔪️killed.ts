/** 🔪️ One full verification of a persistent snapshot in a process of its own that ends itself with SIGKILL in the middle of its copies. Usage: bun 🔪️killed.ts <directory> <copies before the kill> [marker]. */
import {writeFileSync} from "node:fs";
import {snapshotAcquireV1} from "../../🟦️.ts";
import {keptPortsV1} from "./🔌️ports.ts";

const [directory,copies,marker]=process.argv.slice(2) as [string,string,string?];
let seen=0;
await snapshotAcquireV1({root:directory+"/live",lane:"killed",mode:"root",base:directory+"/base",build:true},{...keptPortsV1(directory),fresh:true,afterCopy:()=>{
 if(++seen<Number(copies))return;
 if(marker!==undefined){writeFileSync(marker,"held\n");Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,2000);}
 process.kill(process.pid,"SIGKILL");
}});
