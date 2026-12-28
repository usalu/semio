/** 🪦️ One lender of the exit vectors: lends a token of the pool in its environment, says so, then leaves the way it was told to; when its stdin ends without a word, because whoever started it is gone, it leaves with code 3.
 * @see ./🟦️.ts */
import {lendJobTokenV1} from "../🟦️.ts";

const [directory,way]=process.argv.slice(2) as [string,string];
const reclaim=lendJobTokenV1(process.env,{directory,freeSlots:8,availableMegabytes:20000});
if(!reclaim)process.exit(2);
process.stdout.write("lent\n");
const told=await new Promise<boolean>(done=>{for(const [event,word] of [["data",true],["end",false],["close",false]] as const)process.stdin.once(event,()=>done(word));});
if(!told)process.exit(3);
if(way==="reclaim")await reclaim();
process.exit(0);
