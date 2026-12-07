/** 🔭️ Contract: `repo service host status` and `stop` act on every live service of the workspace, found by its descriptor and verified process identity, not only on the service of the implementation the caller computed: a superseded, draining or stuck generation is listed by `status` and ended by `stop`, and a stale descriptor (dead pid, other workspace) is neither.
 * @see ../../⌨️command/🌐️host/🟨️.mjs
 * @see ../../🏛️service/🌐️host/🟨️.mjs `liveServicesV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runHostCommandV1} from "../../⌨️command/🌐️host/🟨️.mjs";
import {liveServicesV1} from "../../🏛️service/🌐️host/🟨️.mjs";

const base=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","ag-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const environment={...process.env,XDG_RUNTIME_DIR:base,LOCALAPPDATA:base,TMPDIR:base};
const root="/work/semio",descriptor=(pid:number,row:Record<string,unknown>)=>({v:1,pid,startMs:1000,instance:"i",startedAt:2000+pid,endpoint:"/x.sock",protocol:1,implementation:"ab".repeat(32),identity:{implementation:"ab".repeat(32),root,state:""},busy:0,...row});

test("every live descriptor of the workspace is found, a dead pid and another workspace are not, and a stopping one is",()=>{
 const directory=join(base,"list");mkdirSync(directory,{recursive:true});
 const rows:Record<string,Record<string,unknown>>={
  "host-000000000001.json":descriptor(11,{busy:2}),
  "host-000000000002.json":descriptor(12,{stopping:true}),
  "host-000000000003.json":descriptor(13,{}),
  "host-000000000004.json":descriptor(14,{identity:{root:"/other",state:""}}),
  "host-000000000005.json":descriptor(15,{identity:{root,state:"/state/other"}}),
 };
 for(const [name,row] of Object.entries(rows))writeFileSync(join(directory,name),JSON.stringify(row));
 const found=liveServicesV1({directory,root,alive:pid=>pid!==13});
 expect(found.map(row=>row.pid).sort()).toEqual([11,12,15]);
 expect(found.find(row=>row.pid===12)!.stopping).toBe(true);expect(found.find(row=>row.pid===11)!.busy).toBe(2);
});

const run=async(sub:string,listed:{pid:number;busy:number;stopping:boolean}[])=>{
 const out:string[]=[],signals:string[]=[],gone=new Set<number>();
 const code=await runHostCommandV1({args:[sub],languages:["en"],implementation:"cd".repeat(32),runForeground:async()=>0,command:[],environment,platform:process.platform,cwd:root,stdout:{write:text=>{out.push(text);}},stderr:{write:text=>{out.push(text);}},policy:{statusReplyMilliseconds:100},launchctl:()=>({status:1,stdout:""}),
  services:()=>listed.filter(row=>!gone.has(row.pid)).map(row=>({...row,implementation:"ef".repeat(32),startedAt:1,endpoint:""})),kill:(pid,signal)=>{signals.push(signal+":"+pid);gone.add(pid);},aliveService:pid=>!gone.has(pid)});
 return{code,out:out.join(""),signals};
};

test("status lists services of other generations when none answers for the implementation of the caller",async()=>{
 const result=await run("status",[{pid:21,busy:2,stopping:false},{pid:22,busy:0,stopping:true}]);
 expect(result.code).toBe(0);expect(result.out).toContain("pid 21");expect(result.out).toContain("holds 2 plan(s)");expect(result.out).toContain("pid 22");expect(result.out).toContain("it is stopping");
 expect((await run("status",[])).code).toBe(1);
});

test("stop ends every live generation, says which, and reports a stopped host; with none it says none is running",async()=>{
 const result=await run("stop",[{pid:31,busy:2,stopping:false},{pid:32,busy:0,stopping:true}]);
 expect(result.code).toBe(0);expect(result.signals.sort()).toEqual(["SIGTERM:31","SIGTERM:32"]);expect(result.out).toContain("Stopping 2 repo graph service process(es): 31, 32");expect(result.out).toContain("has stopped");
 const none=await run("stop",[]);expect(none.code).toBe(0);expect(none.signals).toEqual([]);expect(none.out).toContain("No repo graph service is running");
});


test("read-only status resolves a verified current-checkout service without graph admission",async()=>{
 const {statusImplementationV1}=await import("../../⌨️command/🌐️host/🔭️status/🟨️.mjs"),fixture=await import("./status-fixture.json"),{default:Ajv}=await import("ajv");
 const {identity,rows,alivePids,expected}=fixture.default,alive=(pid:number)=>alivePids.includes(pid);
 const accepts=new Ajv().compile({type:"object",required:["pid","implementation","identity"],properties:{pid:{enum:alivePids},implementation:{type:"string",pattern:"^[0-9a-f]{64}$"},identity:{type:"object",required:["root","state"],properties:{root:{const:identity.root},state:{const:identity.state}}}}});
 const independent=rows.filter(row=>accepts(row)).sort((a,b)=>b.startedAt-a.startedAt)[0]?.implementation;
 expect(independent).toBe(expected);expect(statusImplementationV1({identity,rows,alive})).toBe(expected);
 expect(statusImplementationV1({identity,rows:[],alive})).toBeUndefined();
});
