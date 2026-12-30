/** 📒️ Contract: a red test file of a landing is refused only when the stage caused it (a failing test that does not fail on the live tree, whichever files the stage touches), a red that fails the same way on the live tree is a bilingual warning that lands and is recorded in the ledger of the live reds, and the live verdict of a file is computed once per live revision of its inputs.
 * @see ../🧬️schema/🔣️.json */
import {landEmptySuiteTablesV1} from "../../🧪️tests/🗂️suite-tables/🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {spawnSync} from "node:child_process";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,landDeleteV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {landFleetPortsV1,landRetryLaterV1} from "../../⌨️command/🟦️.ts";
import type {LandTestOutcomeV1} from "../../🔬️gates/🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";
import {landRemoteFleetV1,type LandRemotePortV1} from "../../🛰️remote/🟦️.ts";
import {LAND_BASELINE_POLICY_V1,landBaselineClassifyV1,landBaselineLedgerNameV1,landBaselineLedgerPathV1,landBaselineLedgerV1,landBaselineSplitV1,landBaselineTextV1,landBaselineV1,type LandBaselinePortV1,type LandBaselineVerdictV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

const here=import.meta.dir,python=testPythonV1(),checkout=(()=>{let directory=here;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const ajv=new Ajv({strict:false,allowUnionTypes:true}),compile=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`}),inRepo=(name:string,value:unknown)=>validateJsonSchemaSubset({$ref:`#/definitions/${name}`},value,schema as never);
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-baseline-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};
const mini=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts","export const a=1;\n");write(root,"lib/🧪️tests/🟦️.ts","test one\n");
 return {root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const request=(stage:string,language:"en"|"de"="en")=>({mode:"check" as const,directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language,environment:{} as NodeJS.ProcessEnv});
const stageEdit=(env:{root:string;stage:string;limits:LandPolicyV1},edits:Record<string,string>)=>{for(const [file,content] of Object.entries(edits)){landCheckoutV1(env.root,env.stage,[file],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),file,content);}};
const TEST="lib/🧪️tests/🟦️.ts",NOW=1_800_000_000_000,inSlot=()=>new Date(2026,10,27,12,3,0).getTime();
type Red=readonly string[]|null;
const outcome=(names:Red,file=TEST):LandTestOutcomeV1=>names===null?{passed:true,lines:[]}:{passed:false,lines:[file+": failed"],failures:[{file,names,detail:"d"}]};
const world=(root:string,overlay:Red,live:Red|"throw",calls:string[])=>async(request:Readonly<{overlay:string;files:readonly string[]}>):Promise<LandTestOutcomeV1>=>{
 if(!request.files.includes(TEST))return outcome(null);
 const onLive=request.overlay===root;calls.push(onLive?"live":"overlay");
 if(onLive&&live==="throw")throw Error("worker lost");
 return outcome(onLive?live as Red:overlay,request.files[0]);
};
const land=async(env:ReturnType<typeof mini>,overlay:Red,live:Red|"throw",edits:Record<string,string>,language:"en"|"de"="en")=>{
 stageEdit(env,edits);
 const calls:string[]=[],tests=world(env.root,overlay,live,calls),baseline=landBaselineV1({root:env.root,tests,now:()=>NOW});
 const result=await landRunV1(env.root,request(env.stage,language),{...stub,tests,baseline,cacheDirectory:env.cache,now:inSlot},env.limits);
 return {result,calls,gate:result.gates.find(row=>row.id==="tests")!,text:result.gates.find(row=>row.id==="tests")!.detail.join("\n")};
};
const ledger=(root:string)=>JSON.parse(readFileSync(landBaselineLedgerPathV1(root),"utf8")) as {reds:{file:string;names:string[];since:number}[]};

test("policy, verdicts, ledger and cases satisfy the closed schema under both validators and mutations are rejected by both",()=>{
 const row={file:TEST,key:"a".repeat(64),status:"failed",names:["x"],at:5},red={file:TEST,key:"a".repeat(64),names:["x"],since:1,checkedAt:5};
 const documents:[string,unknown][]=[["Policy",LAND_BASELINE_POLICY_V1],["Row",row],["Verdicts",{version:1,rows:[row]}],["Red",red],["Ledger",{version:1,at:9,reds:[red]}],...fixture.cases.map(row=>["Case",row] as [string,unknown])];
 for(const [name,value] of documents){expect(inRepo(name,value),name).toEqual([]);expect(compile(name)(value),name).toBe(true);}
 const mutations:[string,unknown][]=[["Row",{...row,extra:1}],["Row",{...row,status:"unknown"}],["Row",{...row,key:"xyz"}],["Row",{...row,names:["x","x"]}],["Row",{...row,at:-1}],["Verdicts",{version:2,rows:[]}],["Verdicts",{version:1,rows:[{...row,file:""}]}],["Red",{...red,since:"1"}],["Ledger",{version:1,at:9}],["Ledger",{version:1,at:9,reds:[{...red,extra:1}]}],["Case",{...fixture.cases[0],verdict:"maybe"}],["Case",{...fixture.cases[0],live:{status:"gone",names:[]}}]];
 for(const [name,value] of mutations){expect(compile(name)(value),JSON.stringify(value)).toBe(false);expect(inRepo(name,value).length,JSON.stringify(value)).toBeGreaterThan(0);}
 const texts=schema.definitions.Texts.const as Record<string,{en:string;de:string}>,names=(value:string)=>[...value.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]!).sort();
 for(const [key,row] of Object.entries(texts)){expect(row.en.length,key).toBeGreaterThan(0);expect(row.de.length,key).toBeGreaterThan(0);expect(names(row.de),key).toEqual(names(row.en));}
});

test("the verdict on a red test file: the rule, the language-agnostic table and the independent Python implementation agree",()=>{
 const rows=fixture.cases;
 const expected=rows.map(row=>({verdict:row.verdict as LandBaselineVerdictV1,stage:row.stage,preexisting:row.preexisting}));
 expect(rows.map(row=>landBaselineClassifyV1({names:row.names,live:row.live as never}))).toEqual(expected);
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {cases:unknown[]};
 expect(model.cases).toEqual(expected);
});

test("a red unrelated to the stage that fails the same way on the live tree lands with a bilingual warning and is recorded in the ledger of the live reds",scratch(async directory=>{
 const env=mini(directory),{result,calls,gate,text}=await land(env,["old red"],["old red"],{"lib/a.ts":"export const a=2;\n"});
 expect(result.status,JSON.stringify(result.gates)).toBe("checked");expect(gate.status).toBe("passed");expect(calls).toEqual(["overlay","live"]);
 expect(text).toContain(`${TEST}: red on the live tree too, not caused by this stage (1 failing test(s): old red)`);expect(text).toContain(landBaselineLedgerNameV1());
 expect(ledger(env.root).reds.map(row=>[row.file,row.names])).toEqual([[TEST,["old red"]]]);
 const german=mini(join(directory,"de")),again=await land(german,["old red"],["old red"],{"lib/a.ts":"export const a=2;\n"},"de");
 expect(again.gate.status).toBe("passed");expect(again.text).toContain(`${TEST}: auch auf dem Live-Baum rot, nicht von dieser Stage verursacht (1 fehlschlagende(r) Test(s): old red)`);
}));

test("a red that passes on the live tree is caused by the stage and refuses the landing, naming why",scratch(async directory=>{
 const env=mini(directory),{result,gate,text}=await land(env,["new red"],null,{"lib/a.ts":"export const a=2;\n"});
 expect(result.status).toBe("failed");expect(gate.status).toBe("failed");
 expect(text).toContain(`${TEST}: 1 failing test(s): new red [green on the live tree: caused by this stage]`);
 expect(ledger(env.root).reds).toEqual([]);
}));

test("a test the stage touches is judged by the same identity rule: red on the live tree too lands, a new failing test is refused, and the live tree is asked",scratch(async directory=>{
 const env=mini(directory),{result,calls,text}=await land(env,["same"],["same"],{"lib/a.ts":"export const a=2;\n",[TEST]:"test two\n"});
 expect(result.status,JSON.stringify(result.gates)).toBe("checked");expect(calls).toEqual(["overlay","live"]);expect(text).toContain("red on the live tree too, not caused by this stage");
 const fixtureTouch=mini(join(directory,"f")),touchedFixture=await land(fixtureTouch,["same"],["same"],{"lib/a.ts":"export const a=2;\n","lib/🧪️tests/🧫️fixture.json":"{}\n"});
 expect(touchedFixture.result.status).toBe("checked");expect(touchedFixture.calls).toEqual(["overlay","live"]);
 const worse=mini(join(directory,"w")),added=await land(worse,["same","extra"],["same"],{[TEST]:"test two\n"});
 expect(added.result.status).toBe("failed");expect(added.text).toContain("1 failing test(s): extra [green on the live tree: caused by this stage]");
}));

test("a stage that adds a failing test beside a live red one is refused for the new test only",scratch(async directory=>{
 const env=mini(directory),{result,text}=await land(env,["old","new"],["old"],{"lib/a.ts":"export const a=2;\n"});
 expect(result.status).toBe("failed");expect(text).toContain(`${TEST}: 1 failing test(s): new [green on the live tree: caused by this stage]`);expect(text).not.toContain("failing test(s): old");
}));

test("a red whose live measurement did not complete is measured once more and, when it stays lost, is an unverified gate that the train retries, never a red caused by the stage, and the missing verdict is not cached",scratch(async directory=>{
 const env=mini(directory),first=await land(env,["same"],"throw",{"lib/a.ts":"export const a=2;\n"});
 expect(first.result.status).toBe("failed");expect(first.gate.status).toBe("unverified");expect(first.gate.reason).toBe("baseline");expect(landRetryLaterV1(first.result)).toBe(true);expect(first.calls.filter(call=>call==="live").length).toBe(2);expect(first.text).toContain("the baseline of the live tree did not complete (the run failed: worker lost): this is not a verdict on the change");expect(first.text).not.toContain("caused by this stage");
 expect(existsSync(landBaselineLedgerPathV1(env.root))).toBe(false);
}));

test("a crash without a named test is excused only when the live file crashes the same way",scratch(async directory=>{
 const env=mini(directory),same=await land(env,[],[],{"lib/a.ts":"export const a=2;\n"});
 expect(same.gate.status).toBe("passed");expect(same.text).toContain("fails on the live tree too without a named test");
 const other=mini(join(directory,"o")),worse=await land(other,[],["x"],{"lib/a.ts":"export const a=2;\n"});
 expect(worse.gate.status).toBe("failed");
}));

const split=async(port:LandBaselinePortV1,names:readonly string[])=>landBaselineSplitV1({failures:[{file:TEST,names,detail:"d"}],port,language:"en"});

test("the split asks the port once for every red file, naming the files whose verdict depends on the whole tree, and a port that throws leaves the verdict unknown, while a cancelled run rethrows",async()=>{
 const asked:{files:string[];fresh:string[]}[]=[],port:LandBaselinePortV1=async request=>{asked.push({files:[...request.files],fresh:[...request.fresh??[]]});return request.files.map(file=>({file,status:"failed" as const,names:["x"],cached:true}));};
 const both=await landBaselineSplitV1({failures:[{file:TEST,names:["x"],detail:"d"},{file:"m/🧪️tests/🟦️.ts",names:["x"],detail:"d"}],fresh:["m/🧪️tests/🟦️.ts"],port,language:"de"});
 expect(asked).toEqual([{files:[TEST,"m/🧪️tests/🟦️.ts"],fresh:["m/🧪️tests/🟦️.ts"]}]);expect(both.preexisting).toEqual([TEST,"m/🧪️tests/🟦️.ts"]);expect(both.refused).toEqual([]);
 const broken=await split(async()=>{throw Error("boom");},["x"]);
 expect(broken.refused.length).toBe(0);expect(broken.unverified.map(row=>row.file)).toEqual([TEST]);expect(broken.suffix.get(TEST)).toContain("the baseline of the live tree did not complete (the run failed: boom)");
 const controller=new AbortController();controller.abort();
 await expect(landBaselineSplitV1({failures:[{file:TEST,names:["x"],detail:"d"}],port:async()=>{throw Error("aborted");},language:"en",signal:controller.signal})).rejects.toThrow("aborted");
 expect((await split(async request=>[],["x"])).suffix.get(TEST)).toContain("the run named no result for the file");
});

const put=(root:string,text:string)=>write(root,TEST,text);
const portOf=(root:string,calls:string[][],answers:Record<string,Red>,now:{at:number},extra:{remote?:LandRemotePortV1}={})=>landBaselineV1({root,now:()=>now.at,...extra,tests:async request=>{calls.push([...request.files]);return {passed:request.files.every(file=>answers[file]===null),lines:[],failures:request.files.filter(file=>answers[file]!==null).map(file=>({file,names:answers[file]!,detail:"d"}))};}});
const ask=(port:LandBaselinePortV1,...files:string[])=>port({files,language:"en"});

test("the live verdict of a file is computed once per live revision of its inputs and again when the file or its member changes",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[],now={at:NOW};put(root,"v1");write(root,"lib/🧪️tests/🧫️fixture.json","{}");
 const port=portOf(root,calls,{[TEST]:["boom"]},now);
 expect(await ask(port,TEST)).toEqual([{file:TEST,status:"failed",names:["boom"],cached:false}]);
 expect(await ask(port,TEST)).toEqual([{file:TEST,status:"failed",names:["boom"],cached:true}]);expect(calls).toEqual([[TEST]]);
 write(root,"lib/🧪️tests/🧫️fixture.json","{\"changed\":true}");expect((await ask(port,TEST))[0]!.cached).toBe(false);expect(calls.length).toBe(2);
 put(root,"v2");expect((await ask(port,TEST))[0]!.cached).toBe(false);expect(calls.length).toBe(3);
}));

test("a green file is cached too and its verdict holds however much time passes",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[],now={at:NOW};put(root,"v1");
 const port=portOf(root,calls,{[TEST]:null},now);
 expect((await ask(port,TEST))[0]).toEqual({file:TEST,status:"passed",names:[],cached:false});
 now.at+=400*86_400_000;expect((await ask(port,TEST))[0]!.cached).toBe(true);expect(calls.length).toBe(1);
}));

test("the ledger lists the files red on the live tree with the time they were first seen red and drops a file whose inputs changed or that turned green",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[],now={at:NOW},answers:Record<string,Red>={[TEST]:["a"],"lib/🧪️tests/🧫️other.ts":["z"]};put(root,"v1");write(root,"lib/🧪️tests/🧫️other.ts","o1");
 const port=portOf(root,calls,answers,now);
 await ask(port,TEST,"lib/🧪️tests/🧫️other.ts");
 expect(ledger(root).reds.map(row=>[row.file,row.names,row.since])).toEqual([[TEST,["a"],NOW],["lib/🧪️tests/🧫️other.ts",["z"],NOW]]);
 expect(inRepo("Ledger",JSON.parse(readFileSync(landBaselineLedgerPathV1(root),"utf8")))).toEqual([]);
 put(root,"v1b");write(root,"lib/🧪️tests/🧫️other.ts","o2");answers[TEST]=["a","b"];answers["lib/🧪️tests/🧫️other.ts"]=null;
 await ask(port,TEST,"lib/🧪️tests/🧫️other.ts");
 expect(ledger(root).reds.map(row=>[row.file,row.names,row.since])).toEqual([[TEST,["a","b"],NOW]]);
 put(root,"v2");expect(landBaselineLedgerV1(root,now.at).reds).toEqual([]);
}));

test("a file runs on an idle fleet worker through the remote port without a delta, else here on the live tree, and a run that names nothing is unknown and never stored",scratch(async directory=>{
 const root=join(directory,"live"),now={at:NOW},calls:string[][]=[];put(root,"v1");
 const gates:string[]=[],remote=(answer:Awaited<ReturnType<LandRemotePortV1>>):LandRemotePortV1=>async request=>{gates.push(request.gate.kind+":"+request.gate.paths.join(",")+":"+request.changeset.entries.length);return answer;};
 const fleet=portOf(root,calls,{[TEST]:null},now,{remote:remote({kind:"verdict",worker:"g1-m15",seconds:1,passed:false,lines:[],failures:[{file:TEST,names:["w"],detail:"d"}]})});
 expect(await ask(fleet,TEST)).toEqual([{file:TEST,status:"failed",names:["w"],cached:false}]);expect(gates).toEqual([`tests:${TEST}:0`]);expect(calls).toEqual([]);
 put(root,"v2");
 const down=portOf(root,calls,{[TEST]:["l"]},now,{remote:remote({kind:"unavailable",reason:"no-idle-machine",detail:"all busy"})});
 expect(await ask(down,TEST)).toEqual([{file:TEST,status:"failed",names:["l"],cached:false}]);expect(calls).toEqual([[TEST]]);
 put(root,"v3");
 const silent=portOf(root,calls,{},now,{remote:remote({kind:"verdict",worker:"g1-m15",seconds:1,passed:false,lines:[],failures:[]})}),rows=await ask(silent,TEST);
 expect(rows[0]!.status).toBe("unverified");expect(rows[0]!.reason).toContain("named no result");
 const verdicts=JSON.parse(readFileSync(join(dirname(landBaselineLedgerPathV1(root)),LAND_BASELINE_POLICY_V1.verdictsFile),"utf8")) as {rows:{file:string;names:string[]}[]};
 expect(verdicts.rows.every(row=>row.names.join()!=="")).toBe(true);
 const unmet=portOf(root,calls,{},now,{remote:remote({kind:"verdict",worker:"g1-m15",seconds:1,passed:true,lines:[],notVerified:[{file:TEST,missing:"docker"}]})});
 expect((await ask(unmet,TEST))[0]!.reason).toContain("not verified on this machine: docker");
}));

test("a file the fleet leaves open in a measurement is measured here and never counted as passed unseen",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[],other="lib/🧪️tests/other.ts";put(root,"v1");write(root,other,"export {};\n");
 const remote:LandRemotePortV1=async()=>({kind:"partial",worker:"g1-m15",seconds:1,passed:true,lines:[],failures:[],open:[{file:other,reason:"no-endpoint",detail:""}]});
 const rows=await ask(portOf(root,calls,{[TEST]:null,[other]:["boom"]},{at:NOW},{remote}),TEST,other);
 expect(calls).toEqual([[other]]);
 expect(rows.map(row=>[row.file,row.status,row.names])).toEqual([[TEST,"passed",[]],[other,"failed",["boom"]]]);
}));

test("the fleet port runs a gate without a delta as the plain checkout test of the live replica and a gate with a delta as an overlay",async()=>{
 const seen:{overlay:boolean;file:string}[]=[],offload=async(input:{overlay?:unknown;file:string})=>{seen.push({overlay:input.overlay!==undefined,file:input.file});return {kind:"done" as const,origin:"w",result:{files:[{file:input.file,status:"passed"}]},exitCode:0,stderr:"",streamed:false,seconds:0};};
 const port=landRemoteFleetV1(checkout,{},{offload:offload as never}),empty={stage:{version:1 as const,id:"x",lane:"x",title:"",bases:{},deletes:[]},entries:[],bytes:new Map()} as LandChangesetV1;
 const verdict=await port({gate:{kind:"tests",paths:[TEST]},changeset:empty,language:"en"});
 expect(verdict.kind).toBe("verdict");expect(seen).toEqual([{overlay:false,file:TEST}]);
 const delta={...empty,entries:[{path:"lib/a.ts",op:"write" as const,base:null,after:"a".repeat(64),area:"x"}],bytes:new Map([["lib/a.ts",new Uint8Array([1])]])} as LandChangesetV1;
 await port({gate:{kind:"tests",paths:[TEST]},changeset:delta,language:"en"});
 expect(seen[1]).toEqual({overlay:true,file:TEST});
});

test("the command gives every landing the live baseline except a verify of files that are already live",()=>{
 expect(typeof landFleetPortsV1(checkout,{},policy as unknown as LandPolicyV1,true).baseline).toBe("function");
 expect(landFleetPortsV1(checkout,{},policy as unknown as LandPolicyV1,false).baseline).toBeUndefined();
 expect(typeof landFleetPortsV1(checkout,{},policy as unknown as LandPolicyV1,false).remote).toBe("function");
 expect(landBaselineTextV1("de","refused.stage")).toContain("verursacht");
});

test("a file named fresh is measured on every run when the port has no scope digest for it, and its verdict is stored for the ledger but never reused, and a file that is not on the live tree has no live verdict and is never run",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[],now={at:NOW};put(root,"v1");
 const port=portOf(root,calls,{[TEST]:null},now),again=()=>port({files:[TEST],fresh:[TEST],language:"en"});
 expect((await again())[0]).toEqual({file:TEST,status:"passed",names:[],cached:false});expect((await again())[0]!.cached).toBe(false);expect(calls).toEqual([[TEST],[TEST]]);
 expect((await ask(port,TEST))[0]!.cached).toBe(false);expect(calls.length).toBe(3);
 const gone=await ask(port,"lib/🧪️tests/🧫️absent.ts");
 expect(gone).toEqual([{file:"lib/🧪️tests/🧫️absent.ts",status:"unknown",names:[],reason:"the test file is not on the live tree, so its tests have no live verdict",cached:false}]);expect(calls.length).toBe(3);
}));
