/** 📮️ The courier for new files that never leave a worker: shared vectors (played again by Python), a worker and a hub over temporary trees and one temporary store, injected clocks and journals.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {appendConflictEventV1} from "../../../🔁️replica/📣️conflicts/🔒️holds/🟦️.ts";
import {courierAbsenceV1,courierArrivalV1,courierAskV1,courierBlockedV1,courierExcuseV1,courierLimitV1,courierManifestV1,courierProposalV1,courierRefusalV1,courierVerdictV1,COURIER_POLICY_V1,type CourierJournalV1,type CourierPutV1} from "../🟦️.ts";
import {courierStateV1,courierWorkerTurnV1,type CourierWorkerV1} from "../👷️worker/🟦️.ts";
import {courierHubTurnV1,courierTakesV1,courierHubStateV1,type CourierHubV1,type CourierJudgedV1} from "../🗄️hub/🟦️.ts";
import {courierGitV1,courierListingV1,courierLoopV1,courierReadV1,runCourierV1,type CourierBeatV1} from "../🔌️adapters/🟦️.ts";
import {resolveReferenceV1} from "../../../🧩️missing-half/🟦️.ts";
import {typescriptFactsV1} from "../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {courierExpandV1,courierGroupsV1} from "../🕸️group/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import groups from "./🧫️fixtures/🕸️groups.json";
import texts from "../📖️texts/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"courier-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const write=(root:string,path:string,text:string,atMs=0):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);utimesSync(join(root,path),atMs/1000,atMs/1000);};
const read=(root:string,path:string):string=>readFileSync(join(root,path),"utf8");
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const journal=(log:Map<string,CourierPutV1[]>,complete=true):CourierJournalV1=>({refresh:async()=>({complete}),history:path=>log.get(path)??[]});
const published=(log:Map<string,CourierPutV1[]>,path:string,origin:string,text:string|null):void=>{log.set(path,[...log.get(path)??[],{origin,operation:text===null?"delete":"put",sha256:text===null?null:sha(text)}]);};
const fits=(name:string,value:unknown):boolean=>new Ajv({strict:false}).compile({$ref:`#/definitions/${name}`,definitions:schema.definitions})(value) as boolean;

test("vectors and texts match their schema, and Python reads the vectors the same",()=>{
 expect([fits("Vectors",fixture),Object.values(texts).every(row=>row.en!==""&&row.de!=="")]).toEqual([true,true]);
 const ran=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py")]);
 expect([ran.exitCode,ran.stderr.toString()]).toEqual([0,""]);
});

for(const row of fixture.verdicts)test(row.name,()=>{
 expect(courierVerdictV1({sha256:row.sha256,live:row.live,history:row.history.map(operation=>({operation:operation as "put"|"delete"})),rival:row.rival,committed:row.committed??undefined,ageMs:row.ageMs,complete:row.complete,elsewhere:row.elsewhere as never,refused:row.refused as never})).toBe(row.expected as never);
});

for(const row of fixture.arrivals)test(row.name,()=>{
 const head=row.head===null?undefined:{origin:row.head.own?"me":"hub",sha256:row.head.sha256};
 expect(courierArrivalV1({origin:"me",live:row.live,announced:row.announced,latest:row.latest,head,settledMs:row.settledMs})).toBe(row.expected as never);
});

for(const row of fixture.refusals)test(row.name,()=>{
 expect(courierRefusalV1(row.path,Buffer.from(row.content),"*.tmp\n**/🤖️generated/\n")??null).toBe(row.expected as never);
});

for(const row of fixture.limits)test(row.name,()=>{
 const rows=row.machines.flatMap(([machine,count])=>Array.from({length:count as number},(_,index)=>({origin:machine as string,path:`${machine}/${index}`}))),taken=new Map<string,number>();
 for(const found of courierLimitV1(rows.map(found=>[found])).flat())taken.set(found.origin,(taken.get(found.origin)??0)+1);
 expect([...taken]).toEqual(row.expected as never);
});

for(const row of fixture.proposals)test(row.name,()=>{
 expect(courierProposalV1(row.versions,row.publishers)?.sha256??null).toBe(row.expected as never);
 const[announced,...others]=row.versions;
 expect(courierVerdictV1({sha256:announced!.sha256,live:null,history:[],rival:false,committed:false,ageMs:0,complete:true,elsewhere:others.map(other=>({machine:other.machine,state:other.sha256===announced!.sha256?"same":"other"}))})).toBe("rival");
});

for(const row of fixture.manifests)test(row.name,()=>{
 expect(courierManifestV1(row.path,row.text,path=>(row.here as string[]).includes(path))??null).toBe(row.expected as never);
});

for(const row of fixture.excuses)test(row.name,()=>{
 expect(courierExcuseV1({enrolled:row.enrolled,retired:row.retired,attestedMs:row.attestedAgeMs===null?undefined:1e12-row.attestedAgeMs},1e12)??null).toBe(row.expected as never);
});

for(const row of fixture.asks)test(row.name,async()=>{
 const calls:number[]=[];
 const answers=await courierAskV1(row.paths,async part=>{calls.push(part.length);return part.length>row.upTo?undefined:part.filter(path=>!(row.never as string[]).includes(path)).map(path=>({path:(row.damaged as string[]).includes(path)&&part.length>1?`${path}\uFFFD`:path}));},200);
 expect({answered:row.paths.filter(path=>answers.has(path)),calls}).toEqual(row.expected);
});

for(const row of fixture.blocked)test(row.name,()=>{
 const silent=new Map<string,number>(),said=new Map<string,number>();
 for(const turn of row.turns)expect(courierBlockedV1(silent,said,new Map(Object.entries(turn.unanswered) as [string,string[]][]),turn.atMs).map(line=>[line.machine,line.count])).toEqual(turn.expected as never);
});

for(const row of fixture.absences)test(row.name,async()=>{
 let calls=0;
 const found=await courierAbsenceV1([row.path],async folders=>{calls+=folders.length;return new Map(folders.flatMap(folder=>{const names=(row.listed as Record<string,string[]|undefined>)[folder];return names===undefined?[]:[[folder,names] as const];}));});
 expect([found.get(row.path),calls]).toEqual([row.expected as "absent"|"present"|"unknown",row.calls]);
});

test("a listing is asked again for its rest, its names are decoded and a truncated folder counts as not listed",async()=>{
 const asked:string[][]=[];
 const found=await courierListingV1(["ä","b","cut"],async({dirs})=>{asked.push([...dirs]);return dirs.includes("b")&&asked.length===1?{rows:[{dir:"%C3%A4",entries:[["%C3%BC.ts","f",1,1]]},{dir:"cut",entries:[]}],rest:["b"],truncated:["cut"]}:{rows:[{dir:"b",entries:[]}],rest:[]};});
 expect([asked,[...found]]).toEqual([[["ä","b","cut"],["b"]],[["ä",["ü.ts"]],["b",[]]]]);
});

test("what the byte bound of a read left out is asked again, without cutting the question into smaller ones",async()=>{
 const asked:number[]=[];
 const rows=await courierReadV1(["a","b","c"],async paths=>{asked.push(paths.length);return{rows:[paths[0]!],rest:paths.slice(1)};});
 expect([asked,rows]).toEqual([[3,2,1],["a","b","c"]]);
 expect(await courierReadV1(["a"],async()=>undefined)).toBeUndefined();
});

function fleet(){
 const worker=temp(),hub=temp(),store=temp(),log=new Map<string,CourierPutV1[]>(),said:string[]=[],logged:CourierJudgedV1[]=[];
 write(hub,".gitignore","*.tmp\n**/🤖️generated/\n");write(worker,".gitignore","*.tmp\n**/🤖️generated/\n");
 const state=courierStateV1(),hubState=courierHubStateV1();
 const tracked=new Set<string>();
 const w:CourierWorkerV1={root:worker,store,origin:"g1-m03",journal:journal(log),untracked:async paths=>paths.filter(path=>!tracked.has(path)),say:line=>said.push(line.en),takes:()=>true};
 const h:CourierHubV1={root:hub,store,origin:"g1-server",journal:journal(log),facts:typescriptFactsV1,worker:async(_,paths)=>new Map(paths.map(path=>[path,existsSync(join(worker,path))?readFileSync(join(worker,path)):null])),committed:async paths=>new Set<string>(),names:async paths=>new Map(paths.map(path=>[path,["live/user.ts"]])),take:true,say:line=>said.push(line.en),log:row=>logged.push(row)};
 const announced=()=>JSON.parse(read(store,"v1/origins/g1-m03/courier.json")) as {rows:{path:string;sha256:string}[];leftOut:number};
 const turn=(changed:readonly string[],ms:number)=>courierWorkerTurnV1(w,state,changed,ms);
 const take=(ms:number,more:Partial<CourierHubV1>={})=>courierHubTurnV1({...h,...more},hubState,ms,0);
 return{worker,hub,store,log,said,logged,state,hubState,w,h,tracked,announced,turn,take};
}

test("a new file is announced after two quiet minutes, taken by the hub and settled when its publication arrives",async()=>{
 const f=fleet(),text="export const x=1;\n";
 write(f.worker,"a/m.ts",text,1000);
 await f.turn(["a/m.ts"],60_000);
 expect(existsSync(join(f.store,"v1/origins/g1-m03/courier.json"))).toBe(false);
 await f.turn([],121_000);
 expect([f.announced().rows.map(row=>[row.path,row.sha256]),fits("Announcement",f.announced())]).toEqual([[["a/m.ts",sha(text)]],true]);
 await f.take(122_000);
 expect([read(f.hub,"a/m.ts"),readdirSync(join(f.hub,"a")),f.logged.map(row=>row.verdict)]).toEqual([text,["m.ts"],["take","created"]]);
 published(f.log,"a/m.ts","g1-server",text);
 await f.turn([],130_000);await f.turn([],300_000);
 expect([f.announced().rows,f.state.entries.size]).toEqual([[],0]);
});

test("the author's newer text goes back when the hub's version of the announced bytes replaces it",async()=>{
 const f=fleet(),first="export const x=1;\n",newer="export const x=2;\n";
 write(f.worker,"m.ts",first);await f.turn(["m.ts"],121_000);await f.take(122_000);
 write(f.worker,"m.ts",newer,123_000);await f.turn(["m.ts"],123_000);
 expect(f.announced().rows).toEqual([]);
 published(f.log,"m.ts","g1-server",first);
 await f.turn([],124_000);
 expect(read(f.worker,"m.ts")).toBe(newer);
 write(f.worker,"m.ts",first,125_000);await f.turn(["m.ts"],125_000);
 expect(read(f.worker,"m.ts")).toBe(newer);
 published(f.log,"m.ts","g1-m03",newer);
 await f.turn([],126_000);
 expect([read(f.worker,"m.ts"),f.state.entries.size]).toEqual([newer,0]);
});

test("a courier that dies after the arrival puts the newer text back when it starts again",async()=>{
 const f=fleet(),first="one\n",newer="two\n";
 write(f.worker,"m.ts",first);await f.turn(["m.ts"],121_000);
 write(f.worker,"m.ts",newer,122_000);await f.turn(["m.ts"],122_000);
 published(f.log,"m.ts","g1-server",first);write(f.worker,"m.ts",first,123_000);
 await courierWorkerTurnV1(f.w,courierStateV1(f.worker),[],124_000);
 expect(read(f.worker,"m.ts")).toBe(newer);
});

test("an edit while the arrival is being answered is not overwritten",async()=>{
 const f=fleet();
 write(f.worker,"m.ts","one\n");await f.turn(["m.ts"],121_000);
 write(f.worker,"m.ts","two\n",122_000);await f.turn(["m.ts"],122_000);
 published(f.log,"m.ts","g1-server","one\n");write(f.worker,"m.ts","one\n",123_000);
 await courierWorkerTurnV1({...f.w,beforeRestore:()=>write(f.worker,"m.ts","three\n",124_000)},f.state,[],124_000);
 expect(read(f.worker,"m.ts")).toBe("three\n");
 await f.turn(["m.ts"],125_000);
 write(f.worker,"m.ts","one\n",126_000);await f.turn(["m.ts"],126_000);
 expect(read(f.worker,"m.ts")).toBe("three\n");
});

test("another content that arrives is left alone and both are reported",async()=>{
 const f=fleet();
 write(f.worker,"m.ts","mine\n");await f.turn(["m.ts"],121_000);
 published(f.log,"m.ts","g1-m07","theirs\n");write(f.worker,"m.ts","theirs\n",122_000);
 await f.turn(["m.ts"],122_000);
 expect([read(f.worker,"m.ts"),f.said.length,f.said[0]!.includes("m.ts"),read(f.worker,`.cache/f/courier/keep/${sha("mine\n")}`)]).toEqual(["theirs\n",1,true,"mine\n"]);
});

test("tracked, published, ignored, generated, held, large and unstable files are not announced",async()=>{
 const f=fleet();
 for(const path of ["tracked.ts","published.ts","x.tmp","a/🤖️generated/g.ts","held.ts","🗑️generated/l.txt","ok.ts"])write(f.worker,path,"x\n");
 write(f.worker,"large.bin","x".repeat(COURIER_POLICY_V1.maximumFileBytes+1));
 f.tracked.add("tracked.ts");published(f.log,"published.ts","g1-m01","x\n");
 appendConflictEventV1(f.worker,{event:"conflict-detected",path:"held.ts",hlc:"g",sha256:sha("x\n"),base:null,local:null,reason:"change-group",held:true,atMs:1});
 await f.turn(["tracked.ts","published.ts","x.tmp","a/🤖️generated/g.ts","held.ts","🗑️generated/l.txt","ok.ts","large.bin"],121_000);
 expect([f.announced().rows.map(row=>row.path),f.announced().leftOut]).toEqual([["ok.ts"],1]);
});

test("an announcement holds at most 500 rows and says how many it left out",async()=>{
 const f=fleet(),paths=Array.from({length:COURIER_POLICY_V1.maximumRows+3},(_,index)=>`n/${index}.ts`);
 for(const path of paths)write(f.worker,path,"x\n");
 await f.turn(paths,121_000);
 expect([f.announced().rows.length,f.announced().leftOut,JSON.stringify(f.announced()).length<=COURIER_POLICY_V1.maximumAnnouncementBytes]).toEqual([500,3,true]);
},30_000);

test("an observing hub logs once and writes nothing, and never takes without a complete answer of git",async()=>{
 const f=fleet();
 write(f.worker,"m.ts","x\n");await f.turn(["m.ts"],121_000);
 await f.take(122_000,{take:false});await f.take(123_000,{take:false});
 expect([existsSync(join(f.hub,"m.ts")),f.logged.map(row=>row.verdict)]).toEqual([false,["take"]]);
 await f.take(124_000,{committed:async()=>undefined});
 expect([existsSync(join(f.hub,"m.ts")),f.logged.at(-1)!.verdict]).toEqual([false,"wait"]);
});

test("files that need each other are taken together, dependencies first, or not at all",async()=>{
 const f=fleet();
 write(f.worker,"s/i.ts",'import "./m";\n');write(f.worker,"s/m.ts",'import "./deep.ts";\n');write(f.worker,"s/deep.ts","export {};\n");
 await f.turn(["s/i.ts","s/m.ts","s/deep.ts"],121_000);
 write(f.hub,"s/deep.ts","other\n");
 await f.take(122_000);
 expect([existsSync(join(f.hub,"s/i.ts")),existsSync(join(f.hub,"s/m.ts")),read(f.hub,"s/deep.ts")]).toEqual([false,false,"other\n"]);
 rmSync(join(f.hub,"s/deep.ts"));
 const order:string[]=[];
 await f.take(123_000,{written:path=>order.push(path)});
 expect(order).toEqual(["s/deep.ts","s/m.ts","s/i.ts"]);
});

test("the hub writes only shared paths inside its tree, checks the blob and never overwrites",async()=>{
 const f=fleet(),row=(path:string,text:string)=>({path,sha256:sha(text),bytes:text.length,modifiedMs:0,announcedMs:0});
 write(f.worker,"m.ts","x\n");await f.turn(["m.ts"],121_000);
 const rows=[row("../out.ts","x\n"),row(".git/hooks/x","x\n"),row(".cache/f/x.ts","x\n"),row("a.tmp","x\n"),{...row("m.ts","x\n"),bytes:3}];
 write(f.store,"v1/origins/g1-m03/courier.json",JSON.stringify({version:1,origin:"g1-m03",atMs:121_000,rows,leftOut:0}));
 await f.take(122_000);
 expect([readdirSync(f.hub),existsSync(join(f.hub,"..","out.ts"))]).toEqual([[".gitignore"],false]);
});

test("a machine has at most 32 files taken in one turn",async()=>{
 const f=fleet(),paths=Array.from({length:70},(_,index)=>`n/${index}.ts`);
 for(const path of paths)write(f.worker,path,"x\n");
 await f.turn(paths,121_000);await f.take(122_000);
 expect(readdirSync(join(f.hub,"n")).length).toBe(32);
 await f.take(123_000);await f.take(124_000);
 expect(readdirSync(join(f.hub,"n")).length).toBe(70);
});

test("turning the switch off stops between two files",async()=>{
 const f=fleet(),paths=["n/a.ts","n/b.ts","n/c.ts"];
 for(const path of paths)write(f.worker,path,"x\n");
 await f.turn(paths,121_000);
 let on=true;
 await f.take(122_000,{take:()=>on,written:()=>{on=false;}});
 expect([readdirSync(join(f.hub,"n")),f.logged.filter(row=>row.verdict==="created").map(row=>row.path)]).toEqual([["a.ts"],["n/a.ts"]]);
});

test("every other machine is asked once for all paths, another version or silence keeps the file back and the row names the machine",async()=>{
 const f=fleet(),asked:string[][]=[];
 write(f.worker,"a.ts","a\n");write(f.worker,"b.ts","b\n");write(f.worker,"c.ts","c\n");
 await f.turn(["a.ts","b.ts","c.ts"],121_000);
 const published_:string[]=[];
 const mesh=async(paths:readonly string[])=>{asked.push([...paths]);return[{machine:"g1-m07",files:new Map<string,string|null>([["a.ts",sha("other\n")],["b.ts",sha("b\n")],["c.ts",null]])},{machine:"g1-m09",files:undefined}];};
 await f.take(122_000,{mesh,standing:async()=>new Map([["g1-m09","never-enrolled" as const]]),publish:async rows=>{published_.push(...rows.map(row=>`${row.path} ${row.verdict}`));},names:async(paths:readonly string[])=>new Map(paths.map(path=>[path,["x.ts"]]))});
 expect([asked,readdirSync(f.hub).filter(name=>name!==".cache").sort(),f.logged.filter(row=>row.verdict==="rival").map(row=>[row.path,row.elsewhere!.find(other=>other.state==="other")!.machine]),f.logged.find(row=>row.path==="b.ts")!.namedBy]).toEqual([[["a.ts","b.ts","c.ts"]],[".gitignore","b.ts","c.ts"],[["a.ts","g1-m07"]],["x.ts"]]);
 expect([published_,f.logged.find(row=>row.path==="c.ts")!.reason]).toEqual([["a.ts rival"],"new; not asked: g1-m09 (never-enrolled)"]);
 const g=fleet();write(g.worker,"a.ts","a\n");await g.turn(["a.ts"],121_000);
 await g.take(122_000,{mesh});
 expect([existsSync(join(g.hub,"a.ts")),g.logged[0]!.verdict,g.logged[0]!.reason.includes("g1-m09")||g.logged[0]!.reason.includes("g1-m07")]).toEqual([false,"rival",true]);
});

test("rows from a file are judged without a blob and without writing",async()=>{
 const f=fleet(),mesh=async()=>[{machine:"g1-m21",files:new Map<string,string|null>([["r.ts",sha("r\n")]]),contents:new Map([["r.ts",Buffer.from("r\n")]])}];
 const rows=await f.take(1000,{take:false,mesh,rows:[{origin:"g1-m21",path:"r.ts",sha256:sha("r\n"),bytes:2}]});
 expect([rows.map(row=>[row.machine,row.path,row.verdict]),existsSync(join(f.hub,"r.ts"))]).toEqual([[["g1-m21","r.ts","take"]],false]);
});

test("a new manifest is created before the workspace that names it, and a workspace naming nothing that is here waits",async()=>{
 const f=fleet(),order:string[]=[];
 write(f.worker,"w/Cargo.toml",'[workspace]\nmembers=["a"]\n');write(f.worker,"w/a/Cargo.toml",'[package]\nname="a"\n');write(f.worker,"w/a/src/lib.rs","mod part;\n");write(f.worker,"w/a/src/part.rs","\n");
 write(f.worker,"x/Cargo.toml",'[workspace]\nmembers=["gone"]\n');
 await f.turn(["w/Cargo.toml","w/a/Cargo.toml","w/a/src/lib.rs","w/a/src/part.rs","x/Cargo.toml"],121_000);
 await f.take(122_000,{written:path=>order.push(path)});
 expect([order,f.logged.find(row=>row.path==="x/Cargo.toml")!.reason]).toEqual([["w/a/src/part.rs","w/a/src/lib.rs","w/a/Cargo.toml","w/Cargo.toml"],"names x/gone/Cargo.toml, which is not here"]);
});

test("a rival row proposes the version of the machine that published the importer on live",async()=>{
 const f=fleet();
 write(f.worker,"r.ts","mine\n");await f.turn(["r.ts"],121_000);
 published(f.log,"user.ts","g1-m18","user\n");
 const mesh=async()=>[{machine:"g1-m18",files:new Map<string,string|null>([["r.ts",sha("theirs\n")]])}];
 const rows=await f.take(122_000,{mesh,names:async()=>new Map([["r.ts",["user.ts"]]])});
 expect([rows[0]!.verdict,rows[0]!.proposal,existsSync(join(f.hub,"r.ts"))]).toEqual(["rival",{machine:"g1-m18",sha256:sha("theirs\n")},false]);
});

const blobs=(store:string):string[]=>existsSync(join(store,"v1","blobs"))?readdirSync(join(store,"v1","blobs"),{recursive:true}).map(String).sort():[];

for(const takes of[true,false])test(`a worker turn never writes a content into the store, ${takes?"in take":"in observe"} mode, also for a file announced and then edited`,async()=>{
 const f=fleet();
 write(f.store,"v1/blobs/aa/kept","x");
 const before=blobs(f.store),worker={...f.w,takes:()=>takes};
 write(f.worker,"a.ts","one\n");
 await courierWorkerTurnV1(worker,f.state,["a.ts"],121_000);
 write(f.worker,"a.ts","two\n",122_000);
 await courierWorkerTurnV1(worker,f.state,["a.ts"],122_000);
 await courierWorkerTurnV1(worker,f.state,[],300_000);
 expect([blobs(f.store),f.announced().rows.map(row=>row.sha256)]).toEqual([before,[sha("two\n")]]);
});

test("no module of the change groups that runs beside an author names a function that writes contents",()=>{
 const root=join(import.meta.dir,"..",".."),found:string[]=[];
 for(const path of readdirSync(root,{recursive:true}).map(String)){
  if(!path.endsWith(".ts")||path.includes("🧪️tests"))continue;
  if(/\b(?:storeBlobV1|writeBlobV1|repairBlobV1|copyHashedV1|copyVerifiedV1)\b/u.test(readFileSync(join(root,path),"utf8")))found.push(path);
 }
 expect([found,existsSync(join(root,"📮️courier"))]).toEqual([[],true]);
});

test("a content is read from its machine only for a file judged further, checked, kept outside the store until the file is created; a silent machine means wait",async()=>{
 const f=fleet(),asked:string[][]=[];
 write(f.worker,"a.ts","a\n");write(f.worker,"b.ts","b\n");await f.turn(["a.ts","b.ts"],121_000);
 write(f.hub,"b.ts","other\n");
 const silent=async(_:string,paths:readonly string[])=>{asked.push([...paths]);return new Map<string,Uint8Array|null>();};
 await f.take(122_000,{worker:silent});
 expect([asked,existsSync(join(f.hub,"a.ts")),f.logged.find(row=>row.path==="a.ts")!.verdict]).toEqual([[["a.ts"]],false,"wait"]);
 await f.take(123_000,{take:false});
 expect([read(f.hub,`.cache/f/courier/fetched/${sha("a\n")}`),blobs(f.store)]).toEqual(["a\n",[]]);
 await f.take(124_000);
 expect([read(f.hub,"a.ts"),existsSync(join(f.hub,".cache/f/courier/fetched",sha("a\n")))]).toEqual(["a\n",false]);
});

test("in observe mode the worker only reports a replaced newer text",async()=>{
 const f=fleet();
 write(f.worker,"m.ts","one\n");await f.turn(["m.ts"],121_000);
 write(f.worker,"m.ts","two\n",122_000);await f.turn(["m.ts"],122_000);
 published(f.log,"m.ts","g1-server","one\n");write(f.worker,"m.ts","one\n",123_000);
 for(const at of[124_000,125_000])await courierWorkerTurnV1({...f.w,takes:()=>false},f.state,[],at);
 expect([read(f.worker,"m.ts"),f.said.length,f.said[0]!.includes(sha("two\n"))]).toEqual(["one\n",1,true]);
});

test("names in the store that are no machine folders are skipped",async()=>{
 const f=fleet();
 write(f.worker,"a.ts","a\n");await f.turn(["a.ts"],121_000);
 write(f.store,"v1/origins/._g1-m03/courier.json",read(f.store,"v1/origins/g1-m03/courier.json").replace("a.ts","ghost.ts"));
 expect((await f.take(122_000)).map(row=>[row.machine,row.path])).toEqual([["g1-m03","a.ts"],["g1-m03","a.ts"]]);
});

test("answers are remembered per content, only open ones are asked, the announcing machine is not asked about its own row, and a silent machine is named",async()=>{
 const f=fleet(),asked:string[][]=[];
 let busy=true;
 write(f.worker,"a.ts","a\n");await f.turn(["a.ts"],121_000);
 const mesh=async(paths:readonly string[],_?:AbortSignal,skip?:(machine:string,path:string)=>boolean)=>["g1-m03","g1-m05","g1-m07"].map(machine=>{const wanted=paths.filter(path=>skip?.(machine,path)!==true);if(wanted.length>0)asked.push([machine,...wanted]);return{machine,files:new Map<string,string|null>(machine==="g1-m05"&&busy?[]:wanted.map(path=>[path,null]))};});
 for(const at of[122_000,132_000,142_000])await f.take(at,{mesh,standing:async()=>new Map()});
 expect([asked,existsSync(join(f.hub,"a.ts")),f.logged.map(row=>[row.verdict,row.reason]),f.said.filter(line=>line.includes("g1-m05")).length]).toEqual([[["g1-m05","a.ts"],["g1-m07","a.ts"],["g1-m05","a.ts"],["g1-m05","a.ts"]],false,[["wait","no readable answer of g1-m05"]],1]);
 busy=false;
 await f.take(152_000,{mesh});
 expect([asked.at(-1),read(f.hub,"a.ts")]).toEqual([["g1-m05","a.ts"],"a\n"]);
});

test("a machine that refuses a file it lists keeps the row waiting and the row says so",async()=>{
 const f=fleet();
 write(f.worker,"a.ts","a\n");await f.turn(["a.ts"],121_000);
 await f.take(122_000,{mesh:async()=>[{machine:"g1-m07",files:new Map<string,string|null>(),refuses:new Set(["a.ts"])}],standing:async()=>new Map()});
 expect([existsSync(join(f.hub,"a.ts")),f.logged.map(row=>[row.verdict,row.reason])]).toEqual([false,[["wait","g1-m07 refuses the file"]]]);
});

test("the group vectors match the schema and the Python reading of them",()=>{
 expect(fits("Groups",groups)).toBe(true);
 const ran=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🕸️groups.py")]);
 expect([ran.exitCode,ran.stderr.toString()]).toEqual([0,""]);
});

for(const row of groups.cases)test(row.name,async()=>{
 const live=row.live as unknown as Record<string,string>,worker=row.worker as unknown as Record<string,string>,files=new Map(Object.entries(row.announced as unknown as Record<string,string>).map(([path,text])=>[path,Buffer.from(text)]));
 const expansion=await courierExpandV1(files,{facts:typescriptFactsV1,live:path=>files.has(path)?undefined:live[path],fetch:async paths=>new Map(paths.map(path=>[path,worker[path]===undefined?null:Buffer.from(worker[path]!)]))},{files:row.limit,bytes:1e6});
 const importers=(path:string):string[]=>Object.entries(live).flatMap(([from,text])=>typescriptFactsV1.imports(from,text).some(found=>resolveReferenceV1(from,found.specifier)===path)?[from]:[]);
 const beside=(folder:string)=>{const above=folder.slice(0,folder.lastIndexOf("/")),names=new Map<string,Set<string>>();for(const path of Object.keys(live)){const other=path.slice(0,path.lastIndexOf("/"));if(other!==folder&&other.slice(0,other.lastIndexOf("/"))===above)(names.get(other)??names.set(other,new Set()).get(other)!).add(path.slice(other.length+1));}return[...names.values()];};
 const found=courierGroupsV1([...files.keys()],expansion,{blocked:()=>undefined,referred:(path,members)=>(row.waiting as string[]).includes(path)||importers(path).some(importer=>!members.has(importer)),siblings:beside});
 expect(found.map(group=>({files:[...group.files].sort(),verdict:group.verdict,missing:[...group.missing]})).sort((a,b)=>a.files[0]!<b.files[0]!?-1:1)).toEqual(row.expected as never);
});

test("the hub creates a file only with what it refers to, records the group once and asks the author about work nothing refers to",async()=>{
 const f=fleet(),records:unknown[]=[],asked:string[]=[];
 write(f.worker,"a/i.ts",'import "./m.ts";\n');await f.turn(["a/i.ts"],121_000);
 const worker=async(_:string,paths:readonly string[])=>new Map(paths.map(path=>[path,path==="a/m.ts"?Buffer.from("export {};\n"):path==="a/i.ts"?Buffer.from('import "./m.ts";\n'):null]));
 const more={worker,record:(group:{verdict:string;files:readonly string[];added:readonly string[]})=>records.push([group.verdict,group.files,group.added]),notify:async(origin:string)=>{asked.push(origin);}};
 await f.take(122_000,{...more,names:async paths=>new Map(paths.map(path=>[path,[]]))});
 await f.take(123_000,{...more,names:async paths=>new Map(paths.map(path=>[path,[]]))});
 expect([existsSync(join(f.hub,"a/i.ts")),records,asked]).toEqual([false,[["ask-author",["a/m.ts","a/i.ts"],["a/m.ts"]]],["g1-m03"]]);
 const order:string[]=[];
 await f.take(124_000,{...more,written:path=>order.push(path)});
 expect(order).toEqual(["a/m.ts","a/i.ts"]);
});

test("the switch file asks for take, anything else observes",()=>{
 const root=temp(),path=COURIER_POLICY_V1.switchPath;
 expect(courierTakesV1(root)).toBe(false);
 write(root,path,'{"mode":"take"}');expect(courierTakesV1(root)).toBe(true);
 write(root,path,"{");expect(courierTakesV1(root)).toBe(false);
});

test("the git question names untracked files and finds bytes and deletions in committed history",async()=>{
 const root=temp(),run=(...words:string[])=>Bun.spawnSync(["git","-C",root,"-c","user.name=t","-c","user.email=t@t.test","-c","commit.gpgsign=false",...words],{env:{PATH:process.env.PATH!,HOME:root}});
 run("init","-q");write(root,"ä/old.ts","old\n");write(root,"gone.ts","g\n");run("add","-A");run("commit","-qm","a");rmSync(join(root,"gone.ts"));run("add","-A");run("commit","-qm","b");write(root,"new.ts","n\n");
 const git=courierGitV1(root);
 expect(await git.untracked(["ä/old.ts","new.ts"])).toEqual(["new.ts"]);
 expect([...await git.scan()]).toEqual(["new.ts"]);
 const found=await git.committed([{path:"ä/old.ts",bytes:Buffer.from("old\n")},{path:"gone.ts",bytes:Buffer.from("other\n")},{path:"new.ts",bytes:Buffer.from("old\n")}]);
 expect([...found!].sort()).toEqual(["gone.ts","ä/old.ts"]);
});

test("the git question finds the file that names a lone new file, by the endings it looks through",async()=>{
 const root=temp(),run=(...words:string[])=>Bun.spawnSync(["git","-C",root,"-c","user.name=t","-c","user.email=t@t.test","-c","commit.gpgsign=false",...words],{env:{PATH:process.env.PATH!,HOME:root}});
 run("init","-q");write(root,"src/index.ts",'export {two} from "./two.ts";\n');write(root,"src/notes.md","./two.ts\n");run("add","-A");run("commit","-qm","a");write(root,"src/later.ts",'import "./two.ts";\n');
 const found=await courierGitV1(root).naming(["src/two.ts","src/nobody.ts"]);
 expect([...found.get("src/two.ts")!].sort()).toEqual(["src/index.ts","src/later.ts"]);
 expect(found.get("src/nobody.ts")).toEqual([]);
});

for(const[part,origin]of[["hub","t1-server"],["worker","t1-m01"]] as const)test(`the ${part} part writes its sign of life after the first pass, says so once and leaves with the signal`,async()=>{
 const root=temp(),said:string[]=[],stop=new AbortController();
 write(root,".cache/f/machine.json",JSON.stringify({originId:origin,storeRoot:temp()}));
 Bun.spawnSync(["git","-C",root,"init","-q"],{env:{PATH:process.env.PATH!,HOME:root}});
 write(root,COURIER_POLICY_V1.switchPath,'{"mode":"observe"}');
 await runCourierV1(root,stop.signal,line=>{said.push(line.en,line.de);stop.abort();});
 const beat=JSON.parse(read(root,`🗑️generated/courier/${origin}.beat.json`)) as CourierBeatV1;
 expect([beat.version,beat.part,beat.passes,beat.error,said.length,fits("Beat",beat)]).toEqual([1,part,1,null,2,true]);
},30_000);

test("a lasting fault of a pass is said once and stands in the sign of life",async()=>{
 const root=temp(),said:string[]=[],stop=new AbortController();
 let turns=0;
 await courierLoopV1(root,"t1-m01","worker",stop.signal,line=>said.push(line.en),1,async()=>{if(++turns===3)stop.abort();else throw new Error("store is gone");});
 const beat=JSON.parse(read(root,"🗑️generated/courier/t1-m01.beat.json")) as CourierBeatV1;
 expect([said.filter(line=>line.includes("store is gone")).length,beat.passes,beat.error]).toEqual([1,2,"store is gone"]);
});
