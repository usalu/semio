/** 🎯️ For the test files of one landing log: how many live changes of a time span hit their static import closure, their listed data, and whether the closure is listed at all. Usage: bun drift-hits.ts <log> <from ISO> <to ISO> <out.json> */
import {readFileSync,writeFileSync,realpathSync} from "node:fs";
const root=process.cwd(),B=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const {landClosureV1,landTestInputsV1,landInputMatchesV1}=await import(B+"🚉️land/🔁️recheck/🟦️.ts");
const {landScriptReadsV1}=await import(B+"🚉️land/🧾️unlisted/🟦️.ts");
const {journalReadV1,journalMachineV1,journalSettleV1}=await import(B+"📜️change-journal/🟦️.ts");
const [log,from,to,out]=process.argv.slice(2),a=Date.parse(from!),b=Date.parse(to!);
await journalSettleV1(root,process.env);
const store=journalMachineV1(root,process.env)!.store;
const {readdirSync}=await import("node:fs");
const zero=Object.fromEntries(readdirSync(store+"/v1/origins").map(name=>[name,{segment:0,offset:0}]));
let cursor:any=zero;const events:any[]=[];
for(;;){const read=journalReadV1(store,cursor);if(!read.events.length)break;for(const event of read.events)if(event.atMs>=a&&event.atMs<b)events.push(event);cursor=read.cursor;}
const paths=[...new Set(events.map(event=>event.path as string))].filter(path=>!/^(\.cache|\.🧬semio)\//u.test(path));
const tests=[...new Set([...readFileSync(log!,"utf8").matchAll(/^\[test-file\] 1\/1 (\S+) \(suite/gmu)].map(match=>match[1]!))];
console.log("events",events.length,"paths",paths.length,"tests",tests.length);
const windows=[];for(let at=a;at<b;at+=18e5)windows.push(new Set(events.filter(event=>event.atMs>=at&&event.atMs<at+18e5).map(event=>event.path)));
const rows=[];
for(const file of tests){
 const at=Date.now(),closure=new Set(landClosureV1(root,[file])),inputs=landTestInputsV1(root,[file]);
 const hits=paths.filter(path=>closure.has(path)),data=paths.filter(path=>!closure.has(path)&&inputs.some((input:string)=>input!=="**"&&landInputMatchesV1(input,path)));
 const row={file,closure:closure.size,listed:!inputs.includes("**"),hits:hits.length,data:data.length,windows:windows.map(set=>[...set].filter(path=>closure.has(path)).length),sample:hits.slice(0,5),seconds:(Date.now()-at)/1000};
 rows.push(row);console.log(row.closure,row.listed,row.hits,row.data,JSON.stringify(row.windows),file.split("/").slice(-5).join("/"));
}
writeFileSync(out!,JSON.stringify({from,to,paths,rows},null,1));
