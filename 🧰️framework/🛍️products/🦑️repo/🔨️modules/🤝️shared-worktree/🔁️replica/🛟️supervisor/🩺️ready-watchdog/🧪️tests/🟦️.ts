/** 🧪️ Plays the language-agnostic fixture of the readiness watchdog (`🧫️fixtures/🔣️.json`) against the TypeScript rules; the Rust twin plays the same file and an independent Python oracle recomputes the vectors. Also the end-to-end watchdog on a real store folder with the real blockers store.
 * @see ../🧬️schema/🔣️.json
 * @see ../🟦️.ts
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import sidecars from "../../../🧷️sidecars/🧬️schema/🔣️.json" with {type:"json"};
import {READY_WATCHDOG_POLICY_V1,createReadyWatchdogV1,readReadyRestartsV1,readyBlockerRequestV1,readyVerdictV1} from "../🟦️.ts";
import {ACTIVITY_WATCHDOG_POLICY_V1,activityRestartVerdictV1,createRealActivityWatchdogV1} from "../../🐕️activity-watchdog/🟦️.ts";
import {Blockers} from "../../../../../🚧️blockers/🟦️.ts";

type Fixture={verdict:{name:string;record:Record<string,unknown>|null;agent:Record<string,unknown>|null;agentAlive:boolean;nowMs:number;spawnMs:number;expected:string}[];restart:{name:string;history:number[];nowMs:number;expected:string}[];report:{name:string;state:"restarted"|"limited";expectedSeverity:string;expectedSummary:string}[]};
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")) as Fixture;
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the fixture follows its schema, every verdict occurs and the bound is the bound of the sidecar healer",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$ref:"#/definitions/Fixture",definitions:schema.definitions});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
 for(const verdict of ["unknown","young","fresh","agent-down","agent-young","expired"])expect(fixture.verdict.some(row=>row.expected===verdict),verdict).toBe(true);
 expect(READY_WATCHDOG_POLICY_V1.expireMs).toBe(sidecars.definitions.Protocol.const.expireMilliseconds);
 expect(sidecars.definitions.Expiry.const["build-agent"]).toEqual({file:READY_WATCHDOG_POLICY_V1.record.file,field:READY_WATCHDOG_POLICY_V1.record.field});
 expect(READY_WATCHDOG_POLICY_V1.cooldownMs).toBeGreaterThanOrEqual(READY_WATCHDOG_POLICY_V1.expireMs);
 expect(READY_WATCHDOG_POLICY_V1.pollMs).toBeGreaterThanOrEqual(ACTIVITY_WATCHDOG_POLICY_V1.pollMs);
});

test("the verdict and the restart rate limit equal the fixture",()=>{
 for(const row of fixture.verdict)expect(readyVerdictV1({updatedMs:row.record?.updatedMs,agent:row.agent,agentAlive:row.agentAlive,nowMs:row.nowMs,spawnMs:row.spawnMs}),row.name).toBe(row.expected);
 for(const row of fixture.restart)expect(activityRestartVerdictV1(row.history,row.nowMs,READY_WATCHDOG_POLICY_V1),row.name).toBe(row.expected);
});

test("an independent python oracle agrees with every vector",()=>{
 const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});

test("the blocker request is fleet scoped, bilingual and one blocker for every origin, as the fixture says",()=>{
 for(const row of fixture.report){
  const request=readyBlockerRequestV1("g1-m01",row.state,{file:"ready.json",minutes:2460,pid:92002,reason:"cooldown"});
  expect(request.severity,row.name).toBe(row.expectedSeverity);expect(request.summary,row.name).toBe(row.expectedSummary);
  expect(request.suggestion.scope).toBe("fleet");expect(request.area).toBe("fleet readiness record expired");
  expect(request.suggestion.summary).toContain(" / ");expect(request.suggestion.summary).toContain("v1/origins/g1-m01/ready.json");
  expect(request.evidence).toEqual(["v1/origins/g1-m01/ready.json"]);expect(request.detail).toContain("2460");expect(request.detail).toContain("92002");
 }
 const a=readyBlockerRequestV1("g1-m01","restarted",{file:"ready.json",minutes:10,pid:1,reason:"allowed"}),b=readyBlockerRequestV1("g1-m06","restarted",{file:"ready.json",minutes:99,pid:2,reason:"allowed"});
 expect([a.summary,a.area,a.severity]).toEqual([b.summary,b.area,b.severity]);
});

const NOW=5_000_000_000,SPAWN=NOW-7_200_000;
const harness=(options:{updatedAgeMs?:number|null;agentAgeMs?:number|null;alive?:boolean;history?:number[]}={})=>{
 const root=mkdtempSync(join(tmpdir(),"ready-watchdog-"));scratch.push(root);
 const store=join(root,"store");mkdirSync(join(store,"v1","origins","g1-m01"),{recursive:true});mkdirSync(join(root,".cache","f","boot"),{recursive:true});mkdirSync(join(root,".cache","f","sidecars"),{recursive:true});
 if(options.updatedAgeMs!==null)writeFileSync(join(store,"v1","origins","g1-m01","ready.json"),JSON.stringify({updatedMs:NOW-(options.updatedAgeMs??147_600_000)}));
 if(options.agentAgeMs!==null)writeFileSync(join(root,".cache","f","sidecars","build-agent.json"),JSON.stringify({version:1,name:"build-agent",pid:4242,startMs:1,startedMs:NOW-(options.agentAgeMs??7_200_000),wallMs:NOW,entrySha256:"0".repeat(64)}));
 if(options.history!==undefined)writeFileSync(join(root,".cache","f","boot",READY_WATCHDOG_POLICY_V1.historyFile),JSON.stringify({version:1,restarts:options.history}));
 const ended:number[]=[],said:string[]=[],submitted:unknown[]=[];
 const tick=createReadyWatchdogV1({root,origin:"g1-m01",store,storeMs:2000,spawnMs:SPAWN,now:()=>NOW,alive:()=>options.alive??true,end:pid=>{ended.push(pid);},say:line=>{said.push(line);},submit:request=>{submitted.push(request);return new Blockers(root,"g1-m01").report({...request,evidence:[...request.evidence]});}});
 return {root,tick,ended,said,submitted};
};
const flush=()=>new Promise<void>(done=>{setTimeout(done,50);});

test("a fresh record, a young agent and a dead agent are never ended nor reported",async()=>{
 for(const [options,verdict] of [[{updatedAgeMs:60_000},"fresh"],[{agentAgeMs:60_000},"agent-young"],[{alive:false},"agent-down"],[{agentAgeMs:null},"agent-down"],[{updatedAgeMs:null},"unknown"]] as const){
  const run=harness(options);
  expect(await run.tick(),verdict).toBe(verdict);await flush();
  expect(run.ended).toEqual([]);expect(run.submitted).toEqual([]);expect(readReadyRestartsV1(run.root)).toEqual([]);
 }
});

test("an expired record under a live agent ends the agent once, records the time and files one degrading fleet blocker",async()=>{
 const run=harness();
 expect(await run.tick()).toBe("expired");expect(await run.tick()).toBe("expired");await flush();
 expect(run.ended).toEqual([4242]);
 expect(readReadyRestartsV1(run.root)).toEqual([NOW]);expect(run.said.length).toBe(1);expect(run.said[0]).toContain(" / ");expect(run.said[0]).toContain("4242");
 const list=new Blockers(run.root,"g1-m01").list({},Date.now()).blockers;
 expect(list.length).toBe(1);expect(list[0]!.severity).toBe("degrading");expect(list[0]!.category).toBe("replica");
});

test("a second expiry inside the cool-down is only answered, a spent budget files a blocking blocker and never ends",async()=>{
 const cooling=harness({history:[NOW-1_000_000]});
 expect(await cooling.tick()).toBe("expired");await flush();
 expect(cooling.ended).toEqual([]);expect(cooling.submitted).toEqual([]);expect(cooling.said).toEqual([]);
 const spent=harness({history:[NOW-80_000_000,NOW-70_000_000,NOW-60_000_000,NOW-50_000_000,NOW-40_000_000,NOW-10_000_000]});
 expect(await spent.tick()).toBe("expired");await flush();
 expect(spent.ended).toEqual([]);expect(new Blockers(spent.root,"g1-m01").list({},Date.now()).blockers[0]!.severity).toBe("blocking");
});

test("a torn record is no verdict and never throws; the activity watchdog hosts the readiness poll without changing its own verdict",async()=>{
 const run=harness();writeFileSync(join(run.root,"store","v1","origins","g1-m01","ready.json"),"{\"updatedMs\":");
 expect(await run.tick()).toBe("unknown");expect(run.ended).toEqual([]);
 const hosted=createRealActivityWatchdogV1({root:run.root,origin:"g1-m01",store:join(run.root,"store"),storeMs:2000,environment:{},spawnMs:SPAWN,say:()=>{},restart:()=>{}});
 expect(await hosted()).toBe("invalid");
});
