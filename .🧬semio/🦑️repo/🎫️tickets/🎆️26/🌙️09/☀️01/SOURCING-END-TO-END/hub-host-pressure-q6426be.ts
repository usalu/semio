import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync,statfsSync} from "node:fs";
import {homedir} from "node:os";
import {resolve} from "node:path";
import {eligibleHostPressureV1} from "./hub-host-pressure-policy.ts";

const workspace=process.cwd(),cut="c12174b71443db423bf7cdb070ee0ae3bc9b7e839cb022840e79a4dbe0db20a0";
const source=resolve(homedir(),".lv/o/3f08/c",cut.slice(0,12));
const record=JSON.parse(readFileSync(resolve(source,".snapshot.json"),"utf8"));
if(record.digest!==cut||createHash("sha256").update(readFileSync(resolve(source,".snapshot.rows"))).digest("hex")!==cut)throw Error("Retained source identity changed");
const library=resolve(source,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const {resolveDiskWatermarksV1,readDiskWatermarkOverrideV1}=await import(resolve(library,"🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts"));
const {removeIdleLaneV1}=await import(resolve(library,"⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts"));
const root=resolve(workspace,".cache/b/r/m/u"),idle="q6426be",active="qc2bbd7",budget=resolve(workspace,".🧬semio/🦑️repo/⚡️cache/🎚️machine-budget.json");
const lane=(id:string)=>resolve(root,"l",id),read=(id:string,name:string)=>JSON.parse(readFileSync(resolve(lane(id),name),"utf8"));
const check=()=>{
 try{
  const now=Date.now(),old=lstatSync(lane(idle)),live=lstatSync(lane(active)),metadata=lstatSync(resolve(lane(idle),"lane.json")),row=read(idle,"lane.json"),host=statfsSync(workspace);
  let override;
  try{const st=lstatSync(budget);if(st.isSymbolicLink()||!st.isFile())throw Error("Invalid machine budget");const text=readFileSync(budget,"utf8");JSON.parse(text);const parsed=readDiskWatermarkOverrideV1(text);if(parsed.error)throw Error(parsed.error);override=parsed.value;}
  catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;}
  const marks=resolveDiskWatermarksV1({platform:process.platform,totalBytes:host.blocks*host.bsize,override}),freeBytes=host.bavail*host.bsize;
  const expected=process.platform==="darwin"&&lstatSync(workspace).dev===16777233&&!old.isSymbolicLink()&&old.dev===16777259&&old.ino===2372411&&!live.isSymbolicLink()&&live.dev===old.dev&&live.ino===2540922
   &&read(idle,"product.json").key==="6426be131a7c4ef6887878c1a378c94d2fde13e645386ce3ab7823bfc6df41e9"
   &&read(active,"product.json").key==="c2bbd7f46d435880fd254c50a7b866877fe0d331c03551b094a5c1bb4955c0f3"
   &&row.id===idle&&row.usedMs===1797462849269&&Math.floor(metadata.mtimeMs)===1797462849269&&now-row.usedMs>=4*60*60*1000
   &&(row.holdUntilMs===undefined||Number.isSafeInteger(row.holdUntilMs)&&row.holdUntilMs<=now)&&readdirSync(resolve(lane(idle),"v")).length===0&&readdirSync(resolve(lane(active),"v")).length>0;
  return {expected,enabled:override?.enabled!==false,freeBytes,hardBytes:marks.hardBytes,eligible:eligibleHostPressureV1(expected,override?.enabled!==false,freeBytes,marks.hardBytes)};
 }catch(error){return {expected:false,eligible:false,error:error instanceof Error?error.message:String(error)};}
};
const before=check(),apply=process.argv.includes("--apply");console.log(JSON.stringify({active,idle,apply,...before}));
if(apply&&before.eligible){
 const removed=removeIdleLaneV1(root,idle,Date.now(),(kind:string,detail:unknown)=>console.log(JSON.stringify({kind,detail})),undefined,()=>check().eligible);
 const after=statfsSync(workspace);console.log(JSON.stringify({removed,hostFreeAfterBytes:after.bavail*after.bsize}));if(!removed)process.exitCode=1;
}
