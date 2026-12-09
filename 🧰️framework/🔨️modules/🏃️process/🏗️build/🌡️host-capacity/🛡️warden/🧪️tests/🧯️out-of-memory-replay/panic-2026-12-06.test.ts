import {TEST_WARDEN_POLICY_V1} from "../🎛️policy/🟦️.ts";
/** 🖥️ Replay of the host panic of 2026-12-06 (a 16 GB Mac, WindowServer starved by 12.9 GiB of compressed memory and 9 GB of swap while 17 subjects sat suspended and the warden sat at critical): the memory snapshot of the panic report is the host of the replay. The independent oracle (`../🪓️memory-safety/🐍️.py`), the TypeScript law and the stored expectation agree; the law terminates managed work on this snapshot, the earlier law of the warden (`decideHostWardenV1` alone) is pinned to what it did, which freed nothing.
 * @see ../🪓️memory-safety/🐍️.py
 * @see ./🧫️fixtures/panic-2026-12-06.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {decideHostWardenV1,type HostWardenDecisionV1,type HostWardenHostV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {applyHostMemorySafetyV1,decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import {memoryVictimFloorV1} from "../../🌊️pressure/🟦️.ts";
import fixture from "./🧫️fixtures/panic-2026-12-06.json";

const policy=TEST_WARDEN_POLICY_V1,pagesToMegabytes=(pages:number):number=>Math.floor(pages*fixture.panic.pageBytes/1048576);
const run=(entry:(typeof fixture.cases)[number])=>{
 const subjects=entry.subjects as unknown as readonly HostWardenSubjectV1[],pending=new Map(Object.entries((entry.input as {pending?:Record<string,number>}).pending??{}));
 const safety=decideHostMemorySafetyV1(policy,entry.host as unknown as HostWardenHostV1,subjects,{swapSustained:entry.input.swapSustained,pending}),applied=applyHostMemorySafetyV1(entry.decision as unknown as HostWardenDecisionV1,safety,subjects).decision;
 return JSON.parse(JSON.stringify({safety,applied:{level:applied.level,hold:applied.hold,trigger:applied.trigger,actions:applied.actions}}));
};
const oracle=(()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("../🪓️memory-safety/🐍️.py",import.meta.url)),"--run",fileURLToPath(new URL("./🧫️fixtures/panic-2026-12-06.json",import.meta.url))]);
 if(done.exitCode!==0)throw Error(done.stderr.toString());
 return JSON.parse(done.stdout.toString()) as readonly unknown[];
})();
const weight=(subject:{megabytes:number;nonresidentMegabytes?:number}):number=>Math.max(subject.megabytes,subject.nonresidentMegabytes??0);

test("the host of the replay is the memory snapshot of the panic report",()=>{
 const host=fixture.cases[0]!.host;
 expect(host.compressedMegabytes).toBe(pagesToMegabytes(fixture.panic.compressorSizePages));
 expect(host.availableMegabytes).toBe(pagesToMegabytes(fixture.panic.freePages+fixture.panic.inactivePages));
 expect(host.compressedMegabytes/host.totalMegabytes).toBeGreaterThan(0.8);
 expect(host.swapUsedMegabytes/host.totalMegabytes).toBeGreaterThan(0.55);
 expect(fixture.cases[0]!.subjects.filter(subject=>subject.suspended).length).toBe(17);
});

test("the replay equals the independent oracle and the stored expectation",()=>{
 fixture.cases.forEach((entry,index)=>{
  expect(run(entry),entry.name).toEqual(oracle[index] as never);
  expect(oracle[index],`stored expectation of ${entry.name}`).toEqual(entry.expect as never);
 });
});

test("on the panic snapshot the law terminates the suspended work, frees more than the distance to the guard ceilings, and spares the interactive services",()=>{
 const entry=fixture.cases[0]!,result=run(entry),byId=new Map(entry.subjects.map(subject=>[subject.id,subject] as const));
 expect(result.safety.depth).toBe(2);
 expect(result.safety.trigger).toBe("compressed-ceiling");
 expect(result.applied.level).toBe("danger");
 const ended:readonly {suspended:boolean}[]=result.safety.terminate.map((victim:{id:string})=>byId.get(victim.id)!);
 expect(ended.length).toBeGreaterThanOrEqual(1);
 expect(ended.length).toBeLessThanOrEqual(policy.memoryTerminateMaximumPerTick);
 expect(ended.every(subject=>subject.suspended)).toBe(true);
 for(const id of["p200","p201","p202","p203","p204","p300","p301"])expect(result.safety.terminate.some((victim:{id:string})=>victim.id===id),id).toBe(false);
 expect(result.applied.actions.every((action:{action:string})=>action.action==="cancel")).toBe(true);
});

test("the earlier law alone never touched the 17 suspended builds (they run below the MCP server of the agent session, so they count as services) and resumed them at once: the panic snapshot needed the memory safety law",()=>{
 const entry=fixture.cases[0]!,subjects=entry.subjects as unknown as readonly HostWardenSubjectV1[];
 const raw=decideHostWardenV1(policy,entry.host as unknown as HostWardenHostV1,subjects,{level:"danger",calmTicks:0,swapMilliseconds:20000});
 const freed=raw.actions.filter(action=>action.action==="cancel").reduce((sum,action)=>sum+weight(entry.subjects.find(subject=>subject.id===action.id)!),0);
 expect(freed,JSON.stringify(raw.actions)).toBeLessThan(run(entry).safety.deficitMegabytes);
 expect(raw.actions.filter(action=>action.action==="resume").length).toBe(17);
 expect(raw.actions.some(action=>action.action==="cancel"&&entry.subjects.find(subject=>subject.id===action.id)?.suspended===true)).toBe(false);
});

test("one tick later what is being terminated counts as freed and is not chosen again; the stage and the running grants stay",()=>{
 const result=run(fixture.cases[2]!);
 expect(result.safety.terminate).toEqual([]);
 expect(result.applied.actions).toEqual([]);
});
