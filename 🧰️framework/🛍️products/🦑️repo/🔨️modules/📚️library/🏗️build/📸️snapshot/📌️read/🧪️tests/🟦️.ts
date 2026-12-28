/** 📌️ Contract: a command that captured a source snapshot hands its digest and folder to the graph service, which reads the project from that folder under keys that name the digest (language-agnostic cases in `./🔣️.json`, independent oracle `./🐍️.py`, the frame checked by Ajv against the authored schema). */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import residentSchema from "../../../🏡️resident/🧬️schema/🔣️.json" with {type:"json"};
import {createGraphPlannerPortV1} from "../../../🏡️resident/🔌️ports/🧭️plan/🟨️.mjs";
import {shareKeyV1,sliceWorkerEnvironmentV1} from "../../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};
import {snapshotKeyV1,snapshotReadHeldV1,snapshotPlanRootsV1,snapshotWorkerV1,snapshotRefresherSetV1,snapshotRefreshV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as {workers:Record<string,{root:string;sourceRoot:string|null}>;keys:Record<string,string>;bindings:Record<string,{root:string;snapshot:boolean}>};
const base=mkdtempSync(join(tmpdir(),"snapshot-read-")),live=realpathSync(base)+"/live",lane=realpathSync(base)+"/lane",other=realpathSync(base)+"/other",main=realpathSync(base)+"/main";
for(const path of [live,lane,other,main,live+"/inside"])mkdirSync(path,{recursive:true});
writeFileSync(base+"/file","x");symlinkSync(lane,base+"/link");
const receiptFile=join(base,"receipt.json"),roots:Record<string,string>={live,lane,other,main,inside:live+"/inside",file:realpathSync(base)+"/file",link:realpathSync(base)+"/link",gone:realpathSync(base)+"/gone",relative:"lane"};

test("consistent digest and root-mode receipts keep graph workspace and project source separate",async()=>{
 for(const row of fixture.bindings){
  const environment:Record<string,string>={};
  if(row.receipt!==null){
   writeFileSync(receiptFile,JSON.stringify({version:1,digest:fixture.digest,files:3,copied:0,removed:0,rounds:1,consistent:row.receipt.consistent,seconds:0,liveRoot:roots[row.receipt.live],snapshotRoot:lane,mode:row.receipt.mode}));
   environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT=receiptFile;environment.SEMIO_SOURCE_SNAPSHOT=row.receipt.marker;
  }
  const candidate="candidate" in row?row.candidate:undefined,workspace="workspace" in row?row.workspace:undefined;
  const selected=roots[candidate??"live"]!,bound=await snapshotPlanRootsV1(environment,selected);
  expect(bound.root,row.id).toBe(workspace===undefined?selected:roots[workspace]);
  expect(bound.snapshot===undefined?"none":"bound",row.id).toBe(row.expect);
  if(bound.snapshot)expect(bound.snapshot).toEqual({digest:fixture.digest,root:lane});
  const modeled=oracle.bindings[row.id]!;expect({root:bound.root,snapshot:bound.snapshot!==undefined},row.id).toEqual({root:roots[modeled.root],snapshot:modeled.snapshot});
 }
});

test("only a dedicated existing lane outside the live root is a usable snapshot",()=>{
 for(const row of fixture.usable)expect(snapshotReadHeldV1({digest:row.digest,root:roots[row.root]},live),row.id).toBe(row.expect);
 expect(snapshotReadHeldV1(undefined,live)).toBe(false);
 expect(snapshotReadHeldV1({digest:fixture.digest},live)).toBe(false);
});

test("the two roots of a load never swap: the workspace stays the original checkout, the project source is the snapshot, and no marker of the service's own start survives",()=>{
 const inherited={SEMIO_SOURCE_SNAPSHOT:fixture.other,SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:"/elsewhere",SEMIO_SOURCE_SNAPSHOT_RECEIPT:"/elsewhere/receipt.json",SEMIO_SOURCE_SNAPSHOT_USED:"/elsewhere/used",SEMIO_WORKSPACE_ROOT:live,PATH:"/bin"};
 for(const row of fixture.workers){
  const request={root:live,arguments:["run","a:b"],...row.snapshot?{snapshot:{digest:fixture.digest,root:lane}}:{},owner:"try:1",grant:"grant-0001"},bound=snapshotWorkerV1(request,sliceWorkerEnvironmentV1(inherited,request)),expected=oracle.workers[row.id]!;
  expect(bound.data.root,row.id).toBe(expected.root==="live"?live:lane);
  expect((bound.data as {sourceRoot?:string}).sourceRoot,row.id).toBe(expected.sourceRoot===null?undefined:expected.sourceRoot==="lane"?lane:live);
  expect("snapshot" in bound.data?bound.data.snapshot:undefined,row.id).toBe(row.snapshot?fixture.digest:undefined);
  expect(Object.keys(bound.environment).filter(name=>name.startsWith("SEMIO_SOURCE_SNAPSHOT")),row.id).toEqual([]);
  expect(bound.environment.SEMIO_MACHINE_STATE_DIRECTORY,row.id).toBe(row.snapshot?join(live,".cache"):undefined);
  expect(bound.environment.SEMIO_WORKSPACE_ROOT,row.id).toBe(live);expect(bound.environment.PATH).toBe("/bin");expect("REPO_ROOT" in bound.environment).toBe(false);
 }
});

test("the keys of a load name the digest: the pool key equals the independent key, two digests never share",()=>{
 for(const row of fixture.keys){
  const request={root:row.root,arguments:row.arguments,tool:row.tool,graphPolicy:row.graphPolicy,...row.grant===null?{}:{grant:row.grant},...row.owner===null?{}:{owner:row.owner},...row.digest===null?{}:{snapshot:{digest:row.digest,root:lane}}};
  expect(shareKeyV1(request),row.id).toBe(oracle.keys[row.id]!);
 }
 expect(new Set(fixture.keys.map(row=>oracle.keys[row.id])).size).toBe(fixture.keys.length);
 expect(snapshotKeyV1(undefined)).toBeNull();expect(snapshotKeyV1({digest:fixture.digest})).toBe(fixture.digest);
});

test("the plan frame carries the snapshot under its closed schema (Ajv)",()=>{
 const ajv=new Ajv({strict:false,allErrors:true});ajv.addSchema(residentSchema as object,"resident");
 const check=ajv.getSchema("resident#/definitions/PlanRequest")!,frame={t:"plan",id:1,workspace:"0123456789ab",root:live,targets:["a:b"],agent:"agent-1",priority:5,language:"en",arguments:["run","a:b"]};
 expect(check({...frame,snapshot:{digest:fixture.digest,root:lane}}),JSON.stringify(check.errors)).toBe(true);
 expect(check(frame),JSON.stringify(check.errors)).toBe(true);
 for(const bad of [{digest:"sha256:abc",root:lane},{digest:fixture.digest},{digest:fixture.digest,root:lane,extra:1},{digest:fixture.digest,root:""}]){
  expect(check({...frame,snapshot:bad}),JSON.stringify(bad)).toBe(false);
 }
 const messages=(residentSchema.definitions as unknown as {Policy:{const:{messages:Record<"en"|"de",Record<string,string>>}}}).Policy.const.messages;
 for(const language of ["en","de"] as const)expect(messages[language]["host-unknown-snapshot"]).toContain("{digest}");
});

test("plans of different snapshots start their loads at once and never wait for each other; plans of one snapshot share one load",async()=>{
 const started:(string|null)[]=[],release:(()=>void)[]=[];
 const loadSlice=(request:{snapshot?:{digest:string}})=>new Promise<{graph:unknown}>(resolve=>{started.push(request.snapshot?.digest??null);release.push(()=>resolve({graph:{projects:{},dependencies:[]}}));});
 const port=createGraphPlannerPortV1({loadGraph:async()=>({projects:{},dependencies:[]}),loadSlice});
 const ask=(digest:string|undefined)=>port.plan({index:{value:{tasks:new Map()}},targets:[],arguments:["run","a:b"],workspace:"w",root:live,agent:"a",priority:5,tool:"nx",graphPolicy:"current",...digest===undefined?{}:{snapshot:{digest,root:lane}},progress:()=>undefined,signal:undefined} as never);
 const first=ask(fixture.digest),second=ask(fixture.other),joined=ask(fixture.digest);
 await new Promise(resolve=>setTimeout(resolve,20));
 expect(started.slice().sort()).toEqual([fixture.digest,fixture.other].sort());
 for(const open of release)open();
 await Promise.all([first,second,joined]);
});

afterAll(()=>rmSync(base,{recursive:true,force:true}));

test("refresh passes the active request environment to the receipt owner",async()=>{
 const environment={SEMIO_SOURCE_SNAPSHOT_RECEIPT:receiptFile,SEMIO_SCRIPT_PROCESS_INVOCATION:"issued-parent"},controller=new AbortController();
 let seen:unknown;
 snapshotRefresherSetV1(receiptFile,async(signal,actual)=>{seen={signal,actual};return {digest:fixture.digest,root:lane};});
 try{expect(await snapshotRefreshV1(environment,controller.signal)).toEqual({digest:fixture.digest,root:lane});expect(seen).toEqual({signal:controller.signal,actual:environment});}
 finally{snapshotRefresherSetV1(receiptFile,undefined);}
});
