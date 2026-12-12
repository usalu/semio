import {withRendererTerminalV1} from "./renderer-terminal-helper.ts";
import fixture from "./renderer-terminal-fixture.json" with {type:"json"};
import {writeFileSync} from "node:fs";
const results=[];
for(const row of fixture){const controller=new AbortController(),events=[];let tick=0,caught=false;try{await withRendererTerminalV1("a".repeat(64),row.name,controller.signal,async()=>{for(const step of row.steps){if(step==="stage-failure")throw Error(step);if(step==="cancel"){controller.abort();controller.signal.throwIfAborted();}}return row.outcome as "reused"|"produced";},event=>events.push(event),()=>tick++);}catch{caught=true;}
if(events.length!==1||events[0].outcome!==row.outcome||caught!==(row.outcome==="failed"||row.outcome==="cancelled"))throw Error(row.name);results.push(events[0]);}
writeFileSync(process.argv[2],JSON.stringify(results));
