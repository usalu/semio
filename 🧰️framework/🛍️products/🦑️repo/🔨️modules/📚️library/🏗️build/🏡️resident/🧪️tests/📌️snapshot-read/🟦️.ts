/** 📌️ Contract: a plan request of a command that captured a source snapshot reaches the slice load with the digest and the folder of that snapshot; loads of different snapshots run at once and share nothing, loads of one snapshot are one load, and a snapshot folder the service cannot read is refused with a typed answer in both languages.
 * @see ../../🏛️service/🌐️host/🟨️.mjs */
import {afterAll,expect,test} from "bun:test";
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HERE} from "../🟦️.ts";
import {createHostServiceV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import {createGraphPlannerPortV1} from "../../🔌️ports/🧭️plan/🟨️.mjs";
import {PlanRefusedErrorV1,requestPlanV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";

const GRAPH=join(HERE,"🧫️fixtures/🛰️host-graph.json");
const base=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","sr-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const digest=(letter:string)=>"sha256:"+letter.repeat(64);

const harness=(name:string)=>{
 const dir=join(base,name);mkdirSync(dir,{recursive:true});
 const env={...process.env,XDG_RUNTIME_DIR:dir,TMPDIR:dir,LOCALAPPDATA:dir} as Record<string,string>,implementation=createHash("sha256").update("impl-"+name).digest("hex"),runtime=hostEndpointsV1(implementation,env);
 const root=join(dir,"live");mkdirSync(root,{recursive:true});copyFileSync(GRAPH,join(root,"graph.json"));const workspace=realpathSync(root);
 const started:{digest:string|null;root:string}[]=[],gates:(()=>void)[]=[];
 const planner=createGraphPlannerPortV1({identify:async()=>"k".repeat(64),loadSlice:request=>new Promise(resolve=>{started.push({digest:request.snapshot?.digest??null,root:request.snapshot?.root??request.root});gates.push(()=>resolve({graph:JSON.parse(readFileSync(GRAPH,"utf8"))}));})});
 const service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});
 const lane=(letter:string,present=true)=>{const folder=join(dir,"lane-"+letter);if(present)mkdirSync(folder,{recursive:true});return folder;};
 const ask=(agent:string,letter:string,folder:string)=>{
  const receipt=join(dir,"receipt-"+agent+".json");
  writeFileSync(receipt,JSON.stringify({version:1,digest:digest(letter),files:1,copied:0,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:workspace,snapshotRoot:folder,mode:"digest"}));
  return requestPlanV1({root:workspace,implementation,targets:["app:test"],agent,arguments:["run","app:test"],tool:"nx",language:"en",environment:{...env,SEMIO_SOURCE_SNAPSHOT:digest(letter),SEMIO_SOURCE_SNAPSHOT_RECEIPT:receipt},spawnService:async()=>{await service.start();}});
 };
 return {service,started,gates,lane,ask,workspace};
};

test("loads of different snapshots start at once and share nothing: each load names its own digest and folder",async()=>{
 const {service,started,gates,lane,ask}=harness("different"),first=lane("a"),second=lane("b");
 const one=ask("agent-1","a",first),two=ask("agent-2","b",second);
 for(let waited=0;started.length<2&&waited<200;waited++)await Bun.sleep(50);
 expect(started.map(row=>row.digest).sort()).toEqual([digest("a"),digest("b")]);
 expect(new Set(started.map(row=>row.root))).toEqual(new Set([first,second]));
 for(const open of gates)open();
 const [left,right]=await Promise.all([one,two]);
 expect(left.reply.t).toBe("plan-reply");expect(right.reply.t).toBe("plan-reply");
 await service.stop("test");
},60000);

test("plans of one snapshot are one load, whichever agent asks",async()=>{
 const {service,started,gates,lane,ask}=harness("same"),folder=lane("c");
 const one=ask("agent-1","c",folder),two=ask("agent-2","c",folder);
 for(let waited=0;started.length<1&&waited<200;waited++)await Bun.sleep(50);
 await Bun.sleep(300);
 expect(started).toEqual([{digest:digest("c"),root:folder}]);
 for(const open of gates)open();
 await Promise.all([one,two]);
 await service.stop("test");
},60000);

test("a snapshot folder that is gone is refused, not read from the live tree",async()=>{
 const {service,started,lane,ask}=harness("gone"),folder=lane("d",false);
 const error=await ask("agent-1","d",folder).then(()=>undefined,(reason:unknown)=>reason);
 expect(error).toBeInstanceOf(PlanRefusedErrorV1);
 const refused=error as PlanRefusedErrorV1;
 expect(refused.code).toBe("invalid");expect(refused.retry).toBe("never");
 expect(refused.message_.en).toContain(digest("d").slice(0,19));expect(refused.message_.de).toContain(digest("d").slice(0,19));
 expect(refused.message_.en).not.toBe(refused.message_.de);
 expect(started).toEqual([]);
 await service.stop("test");
},60000);
