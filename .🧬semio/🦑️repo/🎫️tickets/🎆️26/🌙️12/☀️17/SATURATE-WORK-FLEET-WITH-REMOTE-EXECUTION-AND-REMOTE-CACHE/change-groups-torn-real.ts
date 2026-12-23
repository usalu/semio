import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
const [overlay,root,count]=process.argv.slice(2) as [string,string,string];
const holds=await import(join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🟦️.ts"));
const log=join(root,".cache","f","conflicts","events.jsonl"),wanted=Number(count);
const read=()=>{const rows:{path:string;reason:string}[]=[],torn:string[]=[];if(existsSync(log))for(const line of readFileSync(log,"utf8").split("\n")){if(line==="")continue;try{rows.push(JSON.parse(line));}catch{torn.push(line);}}return {rows,torn};};
const daemon=()=>new Set(read().rows.filter(row=>row.reason==="diverged").map(row=>row.path)).size;
let n=0,repaired=0,compactions=0,most=0,last=0,still=Date.now();
const end=Date.now()+180_000;
while(Date.now()<end){
 const group=`group-${n}`,row=(event:string)=>({event,path:`hammer/${n%50}.ts`,hlc:group,sha256:"0".repeat(64),base:null,local:null,reason:"change-group",held:true,atMs:Date.now()});
 holds.appendConflictEventsV1(root,[row("conflict-detected")]);holds.appendConflictEventsV1(root,[row("conflict-resolved")]);
 if(++n%200===0){most=Math.max(most,read().torn.length);repaired+=holds.repairTornRowsV1(root);if(holds.compactConflictEventsV1(root,"change-group",{quietMilliseconds:10_000,minimumBytes:65_536}))compactions++;
  const now=daemon();if(now!==last){last=now;still=Date.now();}if(now>0&&Date.now()-still>15_000)break;}
}
for(let size=-1,idle=0;idle<20;){await Bun.sleep(1000);const now=readFileSync(log).length;idle=now===size?idle+1:0;size=now;}
repaired+=holds.repairTornRowsV1(root);
const {torn}=read();
console.log(JSON.stringify({files:wanted,daemonRowsPresent:daemon(),appendsByTheSecondWriter:n*2,compactions,repairedRows:repaired,unparsedLines:torn.length}));
