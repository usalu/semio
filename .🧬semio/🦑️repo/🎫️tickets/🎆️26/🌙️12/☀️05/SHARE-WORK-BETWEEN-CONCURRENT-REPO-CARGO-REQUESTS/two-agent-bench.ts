/** 🏎️ Two agents ask `repo test-rust` for one test each at the same moment, while the host is saturated (a blocker holds the whole budget of a private scheduler store, so both requests wait in the queue together, as they do under memory pressure). `merged` lets them join one job; `separate` passes `--no-merge`, which is today's behaviour of two concurrent `repo cargo test` calls. The children are real `repo cargo` runs on the shared store. Measured from the release of the blocker to the end of both: wall time, peak RSS summed over the process tree, Cargo processes, and the unit-cache lookups of the lanes the run used (hits are restores, misses are compiles; a duplicate is a crate compiled more than once).
 * usage: repo tools exec bun -- two-agent-bench.ts <merged|separate> <testA> <testB> <out.json> [cold]
 * Lanes are the ones the runs print (CARGO_TARGET_DIR), never guessed from process ids, which the host reuses within an hour. Hits are `local-hit` and `fleet-hit`. Read `lookups.jsonl` right after the run: the store rotates it.
 * `cold` sets RUSTFLAGS=--cfg=semio_bench_<nonce> for both agents, so every unit key is new and both modes compile the same cold closure. */
import {execFileSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";

const root=resolve(import.meta.dir,"../../../../../../.."),B=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const {runTestRustCliV1}=await import(join(B,"🦀️test-rust/⌨️command/🟦️.ts"));
const {runScheduledInvocationV1}=await import(join(B,"🧭️invocation/🗓️schedule/🟦️.ts"));
const {createFileSchedulerStoreV1}=await import(join(B,"🗓️scheduler/💾️store/🟦️.ts"));
const {runScheduledV1}=await import(join(B,"🗓️scheduler/🎟️ticket/🟦️.ts"));
const {SCHEDULER_POLICY_V1}=await import(join(B,"🗓️scheduler/🟦️.ts"));

const [mode,testA,testB,out,cold]=process.argv.slice(2);
if((mode!=="merged"&&mode!=="separate")||!testA||!testB||!out)throw Error("usage: <merged|separate> <testA> <testB> <out.json> [cold]");
const directory=mkdtempSync(join(tmpdir(),"two-agent-")),policy={...SCHEDULER_POLICY_V1,pollMs:200};
const store=createFileSchedulerStoreV1(directory,policy,{host:()=>({budgetMegabytes:4000})});
const nonce=Date.now().toString(36),base:NodeJS.ProcessEnv={...process.env,...cold==="cold"?{RUSTFLAGS:`--cfg=semio_bench_${nonce}`}:{}};
const lookups=join(root,".cache/b/r/m/u/y/lookups.jsonl");

type Sample={pid:number;ppid:number;rss:number;comm:string};
const tree=():Sample[]=>{
 const rows=execFileSync("ps",["-A","-o","pid=,ppid=,rss=,comm="],{encoding:"utf8"}).split("\n").flatMap(line=>{const m=/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(.*)$/u.exec(line);return m?[{pid:+m[1]!,ppid:+m[2]!,rss:+m[3]!,comm:m[4]!}]:[];});
 const children=new Map<number,Sample[]>();for(const row of rows)children.set(row.ppid,[...children.get(row.ppid)??[],row]);
 const found:Sample[]=[],pending=[process.pid];while(pending.length){const pid=pending.pop()!;for(const child of children.get(pid)??[]){found.push(child);pending.push(child.pid);}}
 return found;
};
let peak=0;const cargo=new Set<number>(),rustc=new Set<number>();
const sample=()=>{try{const rows=tree();peak=Math.max(peak,rows.reduce((sum,row)=>sum+row.rss,0));for(const row of rows){if(/(^|\/)cargo$/u.test(row.comm))cargo.add(row.pid);if(/rustc/u.test(row.comm))rustc.add(row.pid);}}catch{}};

let release!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve;});
const blocker=runScheduledV1(store,{id:"blocker",agent:"blocker",workspace:root,class:"compile",priority:"agent",depth:0,key:"blocker",estimate:{class:"blocker",floorMegabytes:4000,limitMegabytes:4000}},async()=>{await gate;return{exit:"ok" as const};});
await new Promise(resolve=>setTimeout(resolve,500));
const schedule:typeof runScheduledInvocationV1=options=>runScheduledInvocationV1({...options,store});
const agent=(name:string,path:string)=>{const lines:string[]=[];return runTestRustCliV1(root,["test-rust",...mode==="separate"?["--no-merge"]:[],path],{...base,SEMIO_AGENT:name},line=>lines.push(line),{schedule,notice:line=>{lines.push(line);process.stderr.write(`[${name}] ${line}\n`);}}).then(exit=>({exit,lines}));};
const a=agent("bench-a",testA),b=agent("bench-b",testB);
for(;;){const snapshot=await store.snapshot();if(snapshot.queued.reduce((sum:number,job:{tickets:number})=>sum+job.tickets,0)>=2)break;await new Promise(resolve=>setTimeout(resolve,500));}
const started=Date.now();release();await blocker;
const timer=setInterval(sample,250);
const [ra,rb]=await Promise.all([a,b]);
clearInterval(timer);sample();const ended=Date.now();

type Lookup={atMs:number;pid:number;lane:string;crate:string;key:string;outcome:string;values?:Record<string,string>};
const rows:Lookup[]=existsSync(lookups)?readFileSync(lookups,"utf8").split("\n").flatMap(line=>{try{return[JSON.parse(line) as Lookup];}catch{return[];}}).filter(row=>row.atMs>=started&&row.atMs<=ended+1000):[];
const lanes=new Set([...ra.lines,...rb.lines].flatMap(line=>{const match=/CARGO_TARGET_DIR=.*\/u\/l\/([^/]+)\//u.exec(line);return match?[match[1]!]:[];})),ours=rows.filter(row=>lanes.has(row.lane));
const misses=ours.filter(row=>row.outcome==="miss"),unit=(row:Lookup)=>`${row.crate}|${row.values?.["args.target"]??"host"}|${(row.values?.["args.kind"]??"").split(" ").filter(token=>token.startsWith("--crate-type")).join(",")}`;
const distinct=new Set(misses.map(unit));
const result={mode,cold:cold==="cold",tests:[testA,testB],exits:[ra.exit,rb.exit],wallMs:ended-started,peakRssMegabytes:Math.round(peak/1024),cargoProcesses:cargo.size,rustcProcesses:rustc.size,lanes:[...lanes].sort(),lookups:{total:ours.length,hits:ours.filter(row=>row.outcome.endsWith("hit")).length,misses:misses.length},duplicateCompiles:misses.length-distinct.size,merged:[...ra.lines,...rb.lines].some(line=>/Merged into a queued build|zusammengelegt/u.test(line))};
writeFileSync(out,JSON.stringify(result,null,1)+"\n");
process.stdout.write(JSON.stringify(result)+"\n");
rmSync(directory,{recursive:true,force:true});
