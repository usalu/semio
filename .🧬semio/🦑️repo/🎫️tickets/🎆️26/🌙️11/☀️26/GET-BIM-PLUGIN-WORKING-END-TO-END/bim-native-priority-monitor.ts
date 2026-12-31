/** 🎯 Promotes only the currently authenticated frozen lock resolver's capacity request. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync,realpathSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import {systemAncestryV1,type AncestorV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts";

const parentId="20261231T160934492Z-52946-eoa579",readbackPin="684d1e7177445e9b5663d81a9fad3296a13fdc524f14075b8e793bedc171f0c0",anchorPin="6f733090ecfaac5e3da21aeb6ecb79dfd030d2ddbdd480d51d8a706bdc547eaf",planPin="f22a71884e6d24a1ed07f9055fdf0e617b24fe97ce1f25051fa5e67775f0e71c",originalPin="f0a12f482f69f6aa4188ba8281b478581c5b6199e5b84883105b17b3da28055e";
const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),runs=join(root,".cache/f/runs"),sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
type Run=Readonly<{id:string;pid:number;startedAtMs:number;state:string;command:string}>;
type Request=Readonly<{id:string;pid:number;operation:string;needMegabytes:number;waitedMilliseconds:number}>;
type Sample=Readonly<{parent:Run;child:Run;chain:readonly AncestorV1[];queue:readonly Request[];overlay:string;overlayIdentity:string;manifest:string;workspace:string;index:number;count:number;now:number}>;
const format=/^(\d{4})(\d{2})(\d{2})T(\d{2})(\d{2})(\d{2})(\d{3})Z-(\d+)-[a-z0-9]+$/u;
const time=(run:Run)=>{const m=format.exec(run.id);if(!m)return false;const ms=Date.UTC(+m[1]!,+m[2]!-1,+m[3]!,+m[4]!,+m[5]!,+m[6]!,+m[7]!);return ms===run.startedAtMs&&+m[8]===run.pid;};
const sameStart=(started:string,ms:number)=>{const observed=Date.parse(started);return Number.isFinite(observed)&&Math.abs(observed-ms)<2000;};

/** 🔐 Checks one complete observation; the caller must compare a second observation before mutation. */
export function authenticatePrioritySampleV1(sample:Sample):string|undefined{
 const {parent,child,chain,queue,overlay,manifest,workspace,index,count,now}=sample;
 if(parent.id!==parentId||parent.state!=="running"||!time(parent)||child.state!=="running"||!time(child)||child.startedAtMs<parent.startedAtMs||child.startedAtMs>now||count!==254||index<1||index>count)return;
 const expected=join(overlay,...workspace.split("/"),"Cargo.toml");
 const launch=`repo tools exec --cwd ${root} cargo -- update --workspace --manifest-path ${expected}`;
 if(manifest!==expected||!(child.command===launch||Buffer.byteLength(child.command)>=196&&launch.startsWith(child.command)))return;
 const parentIndex=chain.findIndex(row=>row.pid===parent.pid),driverIndex=chain.findIndex(row=>row.command.includes("bim-frozen-lock.ts am anw "+planPin)),own=chain[parentIndex],first=chain[0],driver=chain[driverIndex];
 const command="bim-frozen-lock.ts am anw "+planPin;
 if(parentIndex<2||driverIndex<1||driverIndex>=parentIndex||!own||!first||first.pid!==child.pid||!sameStart(first.started,child.startedAtMs)||!sameStart(own.started,parent.startedAtMs)||!driver||!driver.command.includes(anchorPin)||!own.command.includes(command)||!own.command.includes(anchorPin)||first.command!=="repo cargo --store=isolated --configuration=prototype -- update --workspace --manifest-path "+expected)return;
 const found=queue.filter(row=>row.pid===child.pid&&row.operation==="tool-query"&&row.needMegabytes===512&&/^[a-f0-9]{32}$/u.test(row.id)&&Number.isFinite(row.waitedMilliseconds)&&row.waitedMilliseconds>=0&&now-row.waitedMilliseconds>=child.startedAtMs-2000);
 return found.length===1?found[0]!.id:undefined;
}

/** 🪢 Requires two matching observations immediately before priority handoff. */
export function confirmPriorityHandoffV1(first:Sample,second:Sample):string|undefined{
 const id=authenticatePrioritySampleV1(first);
 return id&&authenticatePrioritySampleV1(second)===id&&second.child.id===first.child.id&&second.overlayIdentity===first.overlayIdentity&&second.workspace===first.workspace&&second.index===first.index&&second.chain[0]?.started===first.chain[0]?.started?id:undefined;
}

function frozenPlan(){
 const bytes=readFileSync(join(generated,"bim-native-lock-plan-readback-1231.json"));assert.equal(sha(bytes),readbackPin,"Reviewed native readback changed");const readback=JSON.parse(bytes.toString("utf8"));
 assert.ok(readback.schema==="semio.bim.native-lock-plan-readback/v1"&&readback.resolveId===parentId&&readback.anchorPin===anchorPin&&readback.planPin===planPin&&readback.affected===254&&Array.isArray(readback.locks?.regenerate)&&readback.locks.regenerate.length===254,"Unexpected native plan");
 const anchor=readFileSync(join(generated,"anw-source.json")),plan=readFileSync(join(generated,"overlay-batch-plan.json")),original=readFileSync(join(generated,"ame-source.json"));
 assert.equal(sha(anchor),anchorPin);assert.equal(sha(plan),planPin);assert.equal(sha(original),originalPin);
 const source=JSON.parse(anchor.toString("utf8"));assert.equal(source.sourceCut,readback.sourceCut);assert.equal(source.planPin,planPin);assert.equal(source.output,"anw");
 return readback.locks.regenerate.map((path:unknown)=>{assert.ok(typeof path==="string"&&path.endsWith("/Cargo.lock")&&!path.includes("\\")&&!path.split("/").some((part:string)=>!part||part==="."||part===".."));return path.slice(0,-"/Cargo.lock".length);}) as string[];
}
function repo(args:string[]){const result=Bun.spawnSync({cmd:["repo","--language=en",...args],cwd:root,stdout:"pipe",stderr:"pipe",maxBuffer:24*1024*1024});if(result.exitCode!==0)throw Error("Repository observation failed: "+result.stderr.toString().slice(0,400));return result.stdout.toString();}
function observe(plan:readonly string[]):Sample|Readonly<{terminal:string}>|undefined{
 const state=JSON.parse(readFileSync(join(runs,parentId,"run.json"),"utf8")) as Run;
 assert.equal(state.id,parentId);assert.ok(time(state));if(state.state!=="running")return {terminal:state.state};
 const output=readFileSync(join(runs,parentId,"output.log"),"utf8"),overlays=[...output.matchAll(/^\[stage\] overlay (.+) \(refreshed\)$/gmu)];assert.equal(overlays.length,1,"Exact overlay record required");
 const overlay=realpathSync(overlays[0]![1]!),info=lstatSync(overlay,{bigint:true});assert.ok(info.isDirectory()&&!info.isSymbolicLink()&&overlay===overlays[0]![1],"Physical overlay required");
 const progress=[...output.matchAll(/^\[stage\] \((\d+)\/(\d+)\) waiting for machine capacity to lock (.+)$/gmu)].at(-1);
 if(!progress)return;const index=Number(progress[1]),count=Number(progress[2]),workspace=progress[3]!;assert.equal(workspace,plan[index-1],"Progress differs from the reviewed ordered plan");
 const manifest=join(overlay,...workspace.split("/"),"Cargo.toml"),physical=realpathSync(manifest),offset=relative(overlay,physical);assert.ok(physical===manifest&&offset!==".."&&!offset.startsWith(".."+sep)&&!offset.startsWith(sep)&&lstatSync(manifest).isFile()&&!lstatSync(manifest).isSymbolicLink(),"Physical workspace manifest required");
 const response=JSON.parse(repo(["capacity","status","--json"])),queue=response.queue as Request[];assert.ok(Array.isArray(queue));
 const matches=queue.filter(row=>row.operation==="tool-query"&&row.needMegabytes===512&&Number.isSafeInteger(row.pid));if(!matches.length)return;
 const candidates:Sample[]=[],names=readdirSync(runs);
 for(const row of matches){
  const matchingNames=names.filter(name=>name.includes("-"+row.pid+"-"));
  for(const name of matchingNames){let child:Run;try{child=JSON.parse(readFileSync(join(runs,name,"run.json"),"utf8"));}catch{continue;}if(child.pid!==row.pid||child.state!=="running")continue;
   const sample={parent:state,child,chain:systemAncestryV1(process.platform,row.pid),queue,overlay,overlayIdentity:String(info.dev)+":"+String(info.ino),manifest,workspace,index,count,now:Date.now()};if(authenticatePrioritySampleV1(sample))candidates.push(sample);
  }
 }
 assert.ok(candidates.length<=1,"Ambiguous matching resolver requests");return candidates[0];
}
if(import.meta.main){
 const args=process.argv.slice(2);assert.ok(args.length===0||args.length===1&&args[0]==="--once","Usage: monitor [--once]");
 const plan=frozenPlan(),seen=new Set(["fe48c18896c3d399299daabf376aea38"]),controller=new AbortController();
 const stop=()=>controller.abort();process.once("SIGINT",stop);process.once("SIGTERM",stop);
 try{while(!controller.signal.aborted){
  const first=observe(plan);
  if(first&&"terminal" in first){console.log(JSON.stringify({status:"parent-terminal",state:first.terminal}));break;}
  if(args[0]==="--once"){console.log(JSON.stringify(first?{status:"authenticated",id:authenticatePrioritySampleV1(first),runId:first.child.id,pid:first.child.pid,workspace:first.workspace,index:first.index,count:first.count,ancestry:first.chain.slice(0,3)}:{status:"no-authenticated-waiter"}));break;}
  if(first){const id=authenticatePrioritySampleV1(first);if(id&&!seen.has(id)){await Bun.sleep(300);const second=observe(plan);if(second&&!("terminal" in second)&&confirmPriorityHandoffV1(first,second)===id){repo(["scheduler","prioritize",id,"--priority=top"]);seen.add(id);console.log(JSON.stringify({status:"prioritized",id,runId:second.child.id,workspace:second.workspace,index:second.index,count:second.count}));}}}
  await Bun.sleep(15000);
 }}finally{process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}
