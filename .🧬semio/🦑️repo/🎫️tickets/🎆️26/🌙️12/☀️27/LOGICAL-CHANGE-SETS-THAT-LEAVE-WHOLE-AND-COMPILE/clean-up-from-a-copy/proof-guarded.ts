/** 🧱️ Runs the STAGE's whole clean-up (`gc`) through the command's door in a closed box over the same planted things as proof.ts: from a throwaway checkout (default) everything stays, from a real checkout (--real) the unguarded run's removals still happen. Only through ../closed-box.sh.
 * Usage: compose.py <box>/stage-run, then closed-box.sh <box> bun proof-guarded.ts <live root> <box>/stage-run [--real] [--dry-run]
 * --real empties the guard's list of system temporary folders, the only way a checkout inside a box can count as a real one, and names no ledger of its own. */
import {existsSync,mkdirSync,rmSync,utimesSync,writeFileSync,readdirSync,lstatSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
const [live,staged,...rest]=process.argv.slice(2),control=rest.includes("--real"),flags=rest.filter(flag=>flag!=="--real"),home=process.env.HOME!,tmp=process.env.TMPDIR!;
if(!home.includes("/scratchpad/"))throw Error("only in the box");
let locked=false;try{writeFileSync("/Users/ueli/.closed-box-probe","x");}catch{locked=true;}
if(!locked)throw Error("the box is open");
const copy=control?join(home,"..","real","checkout"):join(home,"..","copy",".cache","scratch","1-process-a","checkout");
for(const path of[join(home,".l"),join(home,"Library"),join(home,".cache"),join(home,".semio"),join(home,"..","copy"),join(home,"..","real"),tmp])rmSync(path,{recursive:true,force:true});
mkdirSync(join(copy,".cache"),{recursive:true});mkdirSync(tmp,{recursive:true});
const old=(path:string,days:number)=>{const at=Date.now()/1000-days*86400,walk=(entry:string):void=>{if(lstatSync(entry).isDirectory())for(const name of readdirSync(entry))walk(join(entry,name));utimesSync(entry,at,at);};walk(path);};
const plant=(path:string,file:string,days:number)=>{mkdirSync(dirname(join(path,file)),{recursive:true});writeFileSync(join(path,file),"work of another session\n");old(path,days);return path;};
const digest="ab"+"c".repeat(62),things:Record<string,string>={
 "type-check state of another session, 2 days old (home/Library/Caches/semio/typecheck)":plant(join(home,"Library","Caches","semio","typecheck","other-session"),"state.json",2),
 "temporary folder of an ended process of another checkout (TMPDIR/semio-…)":plant(join(tmp,"semio-other-999999-abcdef"),"data.txt",1),
 "stage overlay of another checkout, 5 days old (home/.l/77aa/st-…)":plant(join(home,".l","77aa","st-other-session-abc123"),"file.txt",5),
 "second stage overlay there":plant(join(home,".l","77aa","st-second-session-abc124"),"file.txt",6),
 "third stage overlay there":plant(join(home,".l","77aa","st-third-session-abc125"),"file.txt",7),
 "young type-check state (must stay)":plant(join(home,"Library","Caches","semio","typecheck","young-session"),"state.json",0),
};
const marker=JSON.parse(JSON.stringify((await import(live+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts")).landOverlayMarkerV1)) as string;
for(const [name,days] of[["st-other-session-abc123",5],["st-second-session-abc124",6],["st-third-session-abc125",7]] as const){const path=join(home,".l","77aa",name);writeFileSync(join(path,marker),"{}");old(path,days);}
things["temporary folder without a process number, 8 days old"]=plant(join(tmp,"semio-other-abcdef"),"data.txt",8);
things["footprint log, 9 days old (TMPDIR/semio-footprint)"]=join(plant(join(tmp,"semio-footprint"),"old.jsonl",9),"old.jsonl");
const {mock}=await import("bun:test"),clean=live+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧼️clean/🟦️.ts",real={...await import(clean)};
mock.module(clean,()=>({...real,remoteCleanOpenedV1:()=>undefined,remoteCleanRefusalV1:async()=>undefined}));
const library="/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
if(control){delete process.env.SEMIO_HOST_CAPACITY_DIRECTORY;const file=staged+library+"🧹️cache-gc/🧱️scratch-checkout/🧬️schema/🔣️.json",schema=JSON.parse(readFileSync(file,"utf8"));mock.module(file,()=>({default:{...schema,const:{...schema.const,temporaryDirectories:[]}}}));}
const base=staged+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/";
const {runCacheLedgerCommandV1,runCacheLedgerV1}=await import(base+"⌨️command/🟦️.ts"),{cacheRunnerPortsV1}=await import(base+"🏃️runner/🟦️.ts");
const signal=AbortSignal.timeout(100_000),lines:string[]=[];
const ports=cacheRunnerPortsV1({signal,progress:async()=>{},exclusive:async()=>({release(){}})});
let code:unknown=0;const write=(line:string)=>lines.push(line);
try{await runCacheLedgerV1(copy,["gc",...flags,"--language=en"],null as never,null as never,{environment:process.env,write,collect:async(root:string,args:readonly string[])=>{const done=await runCacheLedgerCommandV1(args,{workspace:root,environment:process.env,write},ports);if(done!==0)process.exitCode=done;}});code=process.exitCode??0;}catch(error){code=String((error as Error).stack).slice(0,700);}
process.exitCode=0;
console.log("checkout",copy.replace(home,"HOME"),"| exit",code);for(const [name,path] of Object.entries(things))console.log(existsSync(path)?"stays  ":"REMOVED",name);
console.log(lines.filter(line=>!/^(Leaving|Not tightening|Collecting)/.test(line)).join("\n").slice(-3500));
const journal=join(process.env.SEMIO_HOST_CAPACITY_DIRECTORY??join(home,"Library","Caches","semio","host-capacity"),"collector-journal.jsonl");
console.log("--- collector journal");console.log(existsSync(journal)?readFileSync(journal,"utf8").trim().split("\n").map(line=>{const row=JSON.parse(line);return[row.area,row.why,row.count??"",row.path.replace(home,"HOME")].join(" | ");}).join("\n"):"none");
console.log(lines.filter(line=>/Dry run only|Removed stage|Nur Probelauf/.test(line)).join("\n").replaceAll(home,"HOME"));
