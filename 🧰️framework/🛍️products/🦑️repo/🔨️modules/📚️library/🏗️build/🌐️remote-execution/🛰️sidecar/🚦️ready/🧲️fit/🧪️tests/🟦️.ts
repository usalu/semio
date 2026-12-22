/** 🧲️ The CLI fit of a fleet worker: vectors checked against an independent Python model and Ajv, the loop over in-memory ports, the observation over a fleet fixture and the native verbs live TypeScript calls. */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {cpSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {nativeRepoLayoutV1} from "../../../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import generation from "../../../../../../../💻️client/🔌️mcp/📥️installation/🧬️schema/🧬️generation.json" with {type:"json"};
import {GREEN_CONTRACTS_V1,greenContractsV1} from "../../../../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {canonicalMcpBinV1} from "../../../../../../📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts";
import {READY_STAGES_V1 as STAGES,createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyStatusV1} from "../../🟦️.ts";
import {observeReadyFitV1,readyFitBackgroundInstallV1,readyFitFailureV1,readyFitFreshV1,readyFitInstallRuleV1,readyFitUnknownVerbV1,readyFitV1,type ReadyFitInputV1,type ReadyFitObservationV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url)),workspace=path("../../../../../../../../../../../");
const scratch:string[]=[];
const temp=()=>{const directory=mkdtempSync(join(tmpdir(),"ready-fit-"));scratch.push(directory);return directory;};
afterAll(()=>{for(const directory of scratch)rmSync(directory,{recursive:true,force:true});});

test("the verdicts, the install rule and the refused verbs equal the vectors and the independent Python model",()=>{
 const validate=new Ajv({strict:false}).compile({...schema.definitions.Input,definitions:schema.definitions});
 for(const row of vectors.cases)expect(validate(row.input),row.name+JSON.stringify(validate.errors)).toBe(true);
 const ours={verdicts:vectors.cases.map(row=>readyFitV1(row.input as ReadyFitInputV1)),rules:vectors.rules.map(row=>readyFitInstallRuleV1(row as Parameters<typeof readyFitInstallRuleV1>[0])),verbs:vectors.verbs.map(row=>readyFitUnknownVerbV1(row.lines)),failures:vectors.failures.map(row=>readyFitFailureV1(row as Parameters<typeof readyFitFailureV1>[0])),background:vectors.background.map(row=>readyFitBackgroundInstallV1(row.environment)),fresh:vectors.fresh.map(row=>readyFitFreshV1(row))};
 for(const key of ["failures","background","fresh"] as const)expect(ours[key]).toEqual(vectors[key].map(row=>row.expect) as never);
 expect(ours.verdicts).toEqual(vectors.cases.map(row=>row.expect) as typeof ours.verdicts);
 expect(ours.rules).toEqual(vectors.rules.map(row=>row.expect));
 expect(ours.verbs).toEqual(vectors.verbs.map(row=>row.expect));
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../🧬️schema/🔣️.json"),path("../../../../../🚪️door/🔣️.json")],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual({...ours,undeclared:[]});
});

test("live TypeScript calls no native verb that the declared list lacks",()=>{
 const python=spawnSync("python3",["-I",path("./🐍️.py"),path("./🔣️.json"),path("../🧬️schema/🔣️.json"),path("../../../../../🚪️door/🔣️.json"),join(workspace,"🧰️framework")],{encoding:"utf8",maxBuffer:1<<24});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout).undeclared,"a new native verb needs a contract change in the same edit, then an entry in Policy.verbs").toEqual([]);
},600_000);

const digests=readyDigestsV1({platform:"macos",hash:()=>"b".repeat(64)}),names=STAGES.map(stage=>stage.name),digestOf=(name:string)=>digests.stages.find(row=>row.name===name)!.digest;
function world(options:Readonly<{fit:(attempts:number)=>ReadyFitObservationV1|undefined;stale?:readonly string[];sleeps?:number;exit?:number;failure?:readonly string[]}>){
 let now=1_000_000,marker=true,state:ReadyLocalStateV1={...emptyReadyStateV1(),stages:Object.fromEntries(digests.stages.map(row=>[row.name,{digest:options.stale?.includes(row.name)?"c".repeat(64):row.digest,doneMs:1_000_000,...row.name==="repo-mcp"?{generation:"one"}:{}}])),readyMs:5};
 const controller=new AbortController(),calls:string[]=[],said:string[]=[],updates:Partial<ReadyStatusV1>[]=[];let sleeps=0;
 const ports:ReadyPortsV1={
  server:false,now:()=>now,jitter:0,cores:4,
  sleep:async milliseconds=>{now+=milliseconds;if(++sleeps>=(options.sleeps??4))controller.abort();},
  digests:async()=>digests,state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
  marker:{exists:()=>marker,write:()=>{marker=true;}},repoPresent:()=>true,generation:()=>"one",human:()=>false,
  lease:createReadyLeaseV1({directory:temp(),owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
  cliFit:async attempts=>options.fit(attempts),
  run:async stage=>{calls.push(stage.name);return{exit:options.exit??0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:1,tail:[...options.failure??[]],...options.failure===undefined?{}:{failure:[...options.failure]}};},
  status:{update:patch=>{updates.push(patch);},heartbeat:()=>{}},say:line=>{said.push(line);},
 };
 return{ports,controller,calls,said,updates,state:()=>state,last:()=>Object.assign({},...updates) as Partial<ReadyStatusV1>};
}
const seen=(verdict:ReadyFitObservationV1["verdict"],release:string|null=null,differs:string[]=[]):ReadyFitObservationV1=>({verdict,release,differs,installed:"own"});

test("a fitting command satisfies the installing stage without running it and the worker is ready",async()=>{
 const w=world({fit:()=>seen("fits"),stale:["repo-mcp"]});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.state().stages["repo-mcp"]).toMatchObject({digest:digestOf("repo-mcp"),generation:"one"});
 expect(w.last()).toMatchObject({state:"ready",ready:true,reason:null});
 expect(names).toContain("repo-mcp");
});

test("without a fitting release the worker keeps its command, stays ready and says awaiting-release once",async()=>{
 const w=world({fit:()=>seen("wait",null,["b"]),stale:["repo-mcp"],sleeps:6});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual([]);
 expect(w.last()).toMatchObject({state:"ready",ready:true,reason:{code:"awaiting-release"}});
 expect(w.said.filter(line=>line.includes("no published CLI release fits"))).toHaveLength(1);
});

test("a fitting release runs the installing stage once; an adoption that did not change the verdict is not repeated",async()=>{
 const w=world({fit:()=>seen("adopt","r2",["b"]),sleeps:8});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["repo-mcp"]);
 expect(w.last()).toMatchObject({state:"ready",ready:true,reason:{code:"awaiting-release"}});
});

test("a stage the installed command refuses for an unknown verb reports awaiting-release naming it",async()=>{
 const w=world({fit:()=>seen("fits"),stale:["dependencies"],exit:2,failure:["Unknown subcommand \"melt\" of \"dependencies\". Known subcommands: sync. Run \"repo dependencies --help\"."],sleeps:1});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls[0]).toBe("dependencies");
 expect(w.said.some(line=>line.includes("repo dependencies melt")&&line.includes("awaiting a CLI release"))).toBe(true);
});

test("a failed adoption leaves no failure behind: the worker stays ready, awaits a release and does not try it again",async()=>{
 const w=world({fit:()=>seen("adopt","r2",["b"]),exit:1,failure:["re-signing failed"],sleeps:8});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["repo-mcp"]);
 expect(w.state().failure).toBeNull();
 expect(w.updates.some(patch=>patch.state==="backoff"||patch.ready===false)).toBe(false);
 expect(w.last()).toMatchObject({state:"ready",ready:true,reason:{code:"awaiting-release"}});
});

test("a stale-launcher refusal ends in waiting, never in a back-off",async()=>{
 const w=world({fit:()=>seen("fits"),stale:["dependencies"],exit:2,failure:["this is the launcher only"],sleeps:6});
 await runReadyV1(w.ports,w.controller.signal);
 expect(w.calls).toEqual(["dependencies"]);
 expect(w.state().failure).toBeNull();
 expect(w.last()).toMatchObject({state:"ready",ready:true,reason:{code:"awaiting-release"}});
});

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
function fleet(origin:string){
 const root=temp(),home=temp(),store=temp();
 for(const row of GREEN_CONTRACTS_V1){const to=join(root,...row.path.split("/"));mkdirSync(dirname(to),{recursive:true});cpSync(join(workspace,row.path),to);}
 mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:origin,groupId:"g1",storeRoot:store}));
 return{root,home,store,see:()=>observeReadyFitV1({root,home,storeRoot:store,environment:{},verify:async()=>false})};
}
function install(home:string,frontend:string){
 const protocol=generation.$defs.Protocol.const,root=nativeRepoLayoutV1(process.platform,home,join(home,"local")).root,id=sha("generation "+frontend);
 mkdirSync(join(root,protocol.directory,id),{recursive:true});
 writeFileSync(join(root,protocol.pointer),JSON.stringify({generation:id}));writeFileSync(join(root,protocol.directory,id,protocol.receipt),JSON.stringify({frontend}));
}

test("an explicit local build fits by the record of its digest even after the output moved on; a worker without one waits; the server is never judged",async()=>{
 expect(await fleet("g1-server").see()).toBeUndefined();
 const worker=fleet("g1-m07");
 expect((await worker.see())?.verdict).toBe("first-install");
 const frontend=sha("own build");install(worker.home,frontend);
 expect((await worker.see())?.verdict).toBe("wait");
 const record=join(dirname(dirname(canonicalMcpBinV1(worker.root,"release"))),"green-contracts",frontend+".json");
 mkdirSync(dirname(record),{recursive:true});writeFileSync(record,JSON.stringify({version:1,binary:frontend,contracts:greenContractsV1(worker.root)}));
 expect((await worker.see())?.verdict).toBe("fits");
});
