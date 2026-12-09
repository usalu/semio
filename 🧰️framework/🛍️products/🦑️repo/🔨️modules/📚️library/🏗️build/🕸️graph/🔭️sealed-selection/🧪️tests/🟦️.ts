/** 🔭️ Contract: the bounded sealed read of a selected scope serves a graph only when the selection, the places of the selected projects, the owner registry and the task prerequisites of both compiler modes agree with the request; every other outcome of a sealed generation is a typed bilingual refusal and a cancellation propagates.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readSealedSelectionV1,sealedSelectionTextV1,type SealedSelectionRefusalV1} from "../🟦️.ts";

type Case=(typeof fixture.cases)[number]&{throws?:string;graph?:{projects:Record<string,string>;selection:string};again?:Record<string,string>;prerequisites?:{prototype:string[]|"throw";release:string[]|"throw"}};
const owners=(rows:Record<string,string>)=>Object.entries(rows).map(([name,root])=>({name,root,manifest:root+"/📋️project.json"}));
const oracle=()=>{const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as ({served:number}|{refused:string})[];};
const graphOf=(row:NonNullable<Case["graph"]>)=>({projects:Object.fromEntries(Object.entries(row.projects).map(([name,root])=>[name,{root}])),admission:{selection:row.selection}});
const run=(row:Case,extra:{signal?:AbortSignal;load?:()=>Promise<never>}={})=>readSealedSelectionV1({
 selection:row.roots.join("+"),roots:row.roots,registry:{owners:owners(fixture.owners)},registryAgain:async()=>({owners:owners(row.again??fixture.owners)}),signal:extra.signal,
 load:extra.load??(async()=>{if(row.throws)throw Object.assign(new Error("sealed generation refused"),{code:row.throws});return graphOf(row.graph!);}),
 prerequisites:async(_graph,mode)=>{const names=row.prerequisites![mode];if(names==="throw")throw Error("Selected prerequisite task missing: app:build");return names;},
});

test("every scenario of the corpus agrees with the independent Python model",async()=>{
 const expected=oracle();
 for(const [index,row] of (fixture.cases as Case[]).entries()){
  const answer=await run(row),want=expected[index]!;
  if("served" in want){expect(answer.kind,row.name).toBe("served");expect((answer as {prerequisites:number}).prerequisites,row.name).toBe(want.served);}
  else{expect(answer.kind,row.name).toBe("refused");expect((answer as {reason:string}).reason,row.name).toBe(want.refused);}
 }
});

test("a refusal never calls the prerequisite walk before the cut is proven and a served answer returns the loaded graph itself",async()=>{
 const row=(fixture.cases as Case[])[0]!;let walks=0;const loaded=graphOf(row.graph!);
 const served=await readSealedSelectionV1({selection:"app",roots:["app"],registry:{owners:owners(fixture.owners)},registryAgain:async()=>({owners:owners(fixture.owners)}),load:async()=>loaded,prerequisites:async()=>{walks++;return["app"];}});
 expect(served.kind==="served"&&served.graph).toBe(loaded);expect(walks).toBe(2);
 walks=0;
 const refused=await readSealedSelectionV1({selection:"other",roots:["app"],registry:{owners:owners(fixture.owners)},registryAgain:async()=>({owners:owners(fixture.owners)}),load:async()=>loaded,prerequisites:async()=>{walks++;return[];}});
 expect(refused).toEqual({kind:"refused",reason:"selection-mismatch"});expect(walks).toBe(0);
});

test("a cancellation propagates from the load, from the prerequisite walk and before anything starts, and a fault that is no refusal propagates too",async()=>{
 const row=(fixture.cases as Case[])[0]!,controller=new AbortController(),reason=new Error("cancelled by the caller");
 controller.abort(reason);
 let loads=0;
 await expect(run(row,{signal:controller.signal,load:async()=>{loads++;throw Error("late");}})).rejects.toThrow("cancelled by the caller");expect(loads).toBe(0);
 const live=new AbortController();
 await expect(readSealedSelectionV1({selection:"app",roots:["app"],registry:{owners:owners(fixture.owners)},registryAgain:async()=>({owners:owners(fixture.owners)}),signal:live.signal,load:async()=>graphOf(row.graph!),prerequisites:async()=>{live.abort(new Error("cancelled in the walk"));throw Object.assign(new Error("aborted"),{name:"AbortError"});}})).rejects.toThrow("aborted");
 await expect(run(row,{load:async()=>{throw Object.assign(new Error("disk failure"),{code:"EIO"});}})).rejects.toThrow("disk failure");
});

test("the refusal texts exist in English and German for every reason",()=>{
 for(const reason of Object.keys(schema.texts) as SealedSelectionRefusalV1[]){
  expect(sealedSelectionTextV1(reason,"en").length).toBeGreaterThan(10);expect(sealedSelectionTextV1(reason,"de").length).toBeGreaterThan(10);expect(sealedSelectionTextV1(reason,"de")).not.toBe(sealedSelectionTextV1(reason,"en"));
 }
 for(const reasons of Object.keys(schema.codes))expect(Object.keys(schema.texts)).toContain(reasons);
});
