/** 🛖️ Which rule keeps or takes stage overlays: live's `land-overlays` collector alone, in the closed box, with its own words. "Nobody has it open" is a stand-in.
 * Usage: closed-box.sh <box> bun overlays.ts <live root> */
import {existsSync,mkdirSync,rmSync,utimesSync,writeFileSync,readdirSync,lstatSync} from "node:fs";
import {join} from "node:path";
import {mock} from "bun:test";
const live=process.argv[2]!,home=process.env.HOME!,L=live+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
if(!home.includes("/scratchpad/"))throw Error("only in the box");
const clean=L+"🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts",real={...await import(clean)};
mock.module(clean,()=>({...real,remoteCleanOpenedV1:()=>undefined,remoteCleanRefusalV1:async()=>undefined}));
const {realDiskWritersV1}=await import(L+"🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts"),{landOverlayMarkerV1}=await import(L+"🚉️land/🪟️overlay/🟦️.ts");
const old=(path:string,hours:number)=>{const at=Date.now()/1000-hours*3600,walk=(entry:string):void=>{if(lstatSync(entry).isDirectory())for(const name of readdirSync(entry))walk(join(entry,name));utimesSync(entry,at,at);};walk(path);};
const run=async(title:string,rows:readonly (readonly [string,number])[],record?:string)=>{
 rmSync(join(home,".l"),{recursive:true,force:true});const base=join(home,".l","77aa");mkdirSync(base,{recursive:true});
 for(const [name,hours] of rows){mkdirSync(join(base,name),{recursive:true});writeFileSync(join(base,name,"only-here.txt"),"work\n");writeFileSync(join(base,name,landOverlayMarkerV1),"{}");writeFileSync(join(base,name+".lock"),"");old(join(base,name),hours);}
 if(record!==undefined){const {writeLandCheckoutRecordV1}=await import(L+"🚉️land/🏷️checkout/🟦️.ts") as any;try{writeLandCheckoutRecordV1?.(base,record);}catch(error){console.log("record:",String(error));}}
 const words:string[]=[],writer=realDiskWritersV1({workspace:join(home,"checkout"),home,tmp:process.env.TMPDIR!,uid:501,environment:process.env,report:(line:string)=>words.push(line)}).find((row:any)=>row.row.id==="land-overlays")!;
 let bytes:unknown;try{bytes=await writer.collect!({needBytes:0});}catch(error){bytes=String((error as Error).stack).slice(0,500);}
 console.log("\n##",title,"| freed",bytes);for(const [name,hours] of rows)console.log(existsSync(join(base,name))?"  stays  ":"  REMOVED",name,hours+" h old");
 for(const word of words)console.log("    says:",word.replaceAll(home,"HOME").slice(0,300));
 const journal=join(home,".l",".r");const files=existsSync(journal)?readdirSync(journal,{recursive:true}):[];console.log("    beside it:",files.map(String).join(", ").slice(0,300));
};
await run("three stages, all older than three days",[["st-a-abc123",80],["st-b-abc124",100],["st-c-abc125",200]]);
await run("five stages, one a day old",[["st-a-abc123",2],["st-b-abc124",30],["st-c-abc125",71],["st-d-abc126",73],["st-e-abc127",300]]);
await run("pool places",[["pool-1",100],["pool-2",150],["pool-3",200],["pool-4",300]]);
{
 const {sweepStageEmergencyV1}=await import(L+"🧹️cache-gc/🪣️stage-sweep/🟦️.ts"),{stageOverlayLockV1}=await import(L+"🚉️land/🎭️stage-run/🧹️retention/🟦️.ts"),{spawn}=await import("node:child_process");
 rmSync(join(home,".l"),{recursive:true,force:true});const base=join(home,".l","77aa"),rows=[["st-just-abc123",0.05],["st-quiet-abc124",0.3],["st-held-abc125",5],["st-mine-abc126",6],["st-older-abc127",8]] as const;
 for(const [name,hours] of rows){mkdirSync(join(base,name),{recursive:true});writeFileSync(join(base,name,"only-here.txt"),"work\n");writeFileSync(join(base,name,landOverlayMarkerV1),"{}");old(join(base,name),hours);}
 const holder=spawn(process.execPath,["-e",`const {stageOverlayLockV1}=await import(${JSON.stringify(L+"🚉️land/🎭️stage-run/🧹️retention/🟦️.ts")});globalThis.keep=stageOverlayLockV1(${JSON.stringify(join(base,"st-held-abc125"))});console.log("held");setInterval(()=>{},1000);`],{stdio:["ignore","pipe","inherit"]});
 await new Promise<void>(done=>holder.stdout!.once("data",()=>done()));
 const words:string[]=[],gone=await sweepStageEmergencyV1({folder:base,nowMs:Date.now(),quietMs:600000,recent:0,stageRoot:join(home,".local","share","semio"),rescue:{root:join(home,".l",".r")},write:(line:string)=>words.push(line)});
 console.log("\n## EMERGENCY, ten quiet minutes, none spared as newest; another process holds st-held");for(const [name,hours] of rows)console.log(existsSync(join(base,name))?"  stays  ":"  REMOVED",name,Math.round(hours*60)+" min old");
 holder.kill();
}
