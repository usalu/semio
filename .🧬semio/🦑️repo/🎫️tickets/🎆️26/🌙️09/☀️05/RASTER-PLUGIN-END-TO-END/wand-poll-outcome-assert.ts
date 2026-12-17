import assert from "node:assert/strict";
import fixture from "./wand-poll-outcome.fixture.json";

type Poll={instance:number;operation:number|string;generation:number|string;drives:number;awaiting:number;submitted:number;rejected:number;outcome:number;terminal:number;fallback:number;error:number;conflict:boolean};
type App={instance:number;operation:number|string;generation:number|string;pending:number;replay:number;progress:number;complete:number;error:number;conflict:boolean};
export function compare(p:Poll,a:App){
 assert.deepEqual([p.instance,String(p.operation),String(p.generation)],[a.instance,String(a.operation),String(a.generation)],"operation authority mismatch");assert(!p.conflict&&!a.conflict,"interleaved diagnostic owner");
 const polls=p.submitted+p.rejected+p.outcome+p.terminal+p.fallback+p.error,application=a.pending+a.replay+a.progress+a.complete+a.error;
 assert(polls<=p.drives&&p.awaiting<=p.drives,"poll or wait count exceeds drives");
 assert(application>0,"no observed application callbacks");assert(application<=p.outcome+p.terminal+p.error,"application callbacks exceed pump outcomes and failures");
 assert(p.drives>application,"no framework-to-application drive overhead in this observation");return {application,frameworkDrives:p.drives,polls};
}
function parse(line:string):Record<string,string>{return Object.fromEntries([...line.matchAll(/([a-z]+)=([^ ]+)/gu)].map(match=>[match[1]!,match[2]!]));}
function row<T>(line:string,fields:readonly string[]):T{const p=parse(line),out:Record<string,number|boolean|string>={};for(const field of fields){const value=p[field];assert(value!==undefined,"missing "+field);if(field==="conflict")out[field]=value==="true";else{assert(/^(0|[1-9][0-9]*)$/u.test(value),field);if(field==="operation"||field==="generation"){assert(BigInt(value)<=0xffff_ffff_ffff_ffffn,field);out[field]=value;}else{const n=Number(value);assert(Number.isSafeInteger(n),field);out[field]=n;}}}return out as T;}
if(import.meta.main){
 if(process.argv.includes("--fixture")){for(const c of fixture.cases){let valid=true;try{compare(c.poll,c.app)}catch{valid=false}assert.equal(valid,c.valid,c.id)}console.log("poll comparison fixture passed",fixture.cases.length);}
 else{const path=process.argv[2];assert(path,"provide diagnostic log path");const text=await Bun.file(path).text(),poll=text.split("\n").filter(line=>line.includes("[TRACE] WAND_POLL_V1 ")),app=text.split("\n").filter(line=>line.includes("[TRACE] WAND_APP_WORK_V1 "));assert.equal(poll.length,1,"one framework operation");assert.equal(app.length,1,"one application operation");console.log(compare(row<Poll>(poll[0]!,["instance","operation","generation","drives","awaiting","submitted","rejected","outcome","terminal","fallback","error","conflict"]),row<App>(app[0]!,["instance","operation","generation","pending","replay","progress","complete","error","conflict"])));}
}
