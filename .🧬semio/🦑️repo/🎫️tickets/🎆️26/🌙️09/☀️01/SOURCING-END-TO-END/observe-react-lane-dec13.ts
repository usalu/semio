import {appendFileSync,existsSync,openSync,readSync,closeSync,readFileSync,readdirSync,statSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const workspace=process.cwd(),ticket=import.meta.dir,name=process.argv[2];
if(!name||!/^[a-z0-9-]+$/.test(name))throw Error("An owned attempt name is required");
const dir=join(ticket,"🗑️generated",name),log=join(dir,"owner.log"),output=join(dir,"lane-observations.jsonl"),pidFile=join(dir,"owner.pid");
const load=async(path:string)=>import(pathToFileURL(join(workspace,path)).href);
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache";
const {lanePathsV1}=await load(base+"/🧵️lane/🟦️.ts"),{UNIT_CACHE_POLICY_V1}=await load(base+"/🔏️key/🟦️.ts"),{readProcessTableSyncV1}=await load(base+"/🧯️stall/🟦️.ts");
const {systemAncestryV1}=await load("🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts");
const cache=join(workspace,".cache/b/r/m/u"),layout=UNIT_CACHE_POLICY_V1.layout;
const read=(path:string)=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return null;}};
const tail=()=>{try{const fd=openSync(log,"r");try{const size=statSync(log).size,n=Math.min(size,262144),buffer=Buffer.alloc(n);readSync(fd,buffer,0,n,size-n);return buffer.toString("utf8");}finally{closeSync(fd);}}catch{return "";}};
let lane:string|undefined,seenOwner=false,stopped=false;process.on("SIGINT",()=>stopped=true);process.on("SIGTERM",()=>stopped=true);
while(!stopped){
 const text=tail(),matches=[...text.matchAll(/(?:lane[ /]|\/u\/l\/)([pq][a-z0-9]{5,11})/gu)];if(matches.length)lane=matches.at(-1)![1];
 let owner=0;try{owner=Number(readFileSync(pidFile,"utf8").trim());}catch{}if(owner>0)seenOwner=true;
 const rows=readProcessTableSyncV1(),selected=new Set([owner]);for(let changed=true;changed;){changed=false;for(const row of rows)if(selected.has(row.ppid)&&!selected.has(row.pid)){selected.add(row.pid);changed=true;}}
 const descendants=rows.filter((row:any)=>selected.has(row.pid)),sample=descendants.filter((row:any)=>row.pid!==owner).sort((a:any,b:any)=>b.cpuSeconds-a.cpuSeconds).slice(0,6).map((row:any)=>({pid:row.pid,ancestry:systemAncestryV1(process.platform,row.pid,12)}));
 let custody=null;if(lane){const paths=lanePathsV1(cache,lane),claim=join(cache,layout.locks,"lane-"+lane+".lock");let markers:string[]=[];try{markers=readdirSync(paths.live).slice(0,32);}catch{}custody={lane,exists:existsSync(paths.base),claim:read(claim),markers:markers.map(name=>({name,row:read(join(paths.live,name))}))};}
 appendFileSync(output,JSON.stringify({at:new Date().toISOString(),owner,custody,descendants,sample})+"\n");
 if(seenOwner&&existsSync(join(dir,"owner.exit")))break;
 await new Promise(done=>setTimeout(done,15000));
}
