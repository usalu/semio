/** 🧒️ One run of the class `overlays` in a process of its own, whose `HOME` is the invented one, so that no code of it can reach a real overlay. usage: bun 🧒️collect.ts <checkout> <home> <dry|run> */
import {realFleetCollectorsV1} from "../../🔌️real/🟦️.ts";

const [root,home,mode]=process.argv.slice(2) as [string,string,string];
const outcome=await realFleetCollectorsV1({root,environment:{HOME:home},home}).overlays!({dryRun:mode==="dry",signal:new AbortController().signal,report:()=>{},advance:()=>{}});
process.stdout.write("\n"+JSON.stringify(outcome)+"\n");
