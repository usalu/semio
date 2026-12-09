/** 🕸️ Contract: the crates, binaries and shared hubs that rebuild when one crate changes equal an independent Python model that expands to a fixed point; dev-only edges and non-members never rebuild anything; the report renders in both languages; progress is reported and a cancellation stops before the next step.
 * @see ../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{FANOUT_POLICY_V1,fanOutParseV1,fanOutRenderV1,fanOutSharedV1,fanOutV1,type FanOutMetadataV1,type FanOutReportV1} from"../🟦️.ts";
import{fanOutArgumentsV1,fanOutOptionNamesV1,runFanOutCommandV1}from"../⌨️command/🟦️.ts";
import{runFanOutV1}from"../🏃️runner/🟦️.ts";
import corpus from"./🔣️.json";

const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1(),metadata=corpus.metadata as unknown as FanOutMetadataV1;
const model=()=>{
 expect(python,"python3 is required for the independent model").toBeTruthy();
 return JSON.parse(Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),join(here,"..","🧬️schema","🔣️.json"),join(here,"🔣️.json")]).stdout.toString()) as Record<string,FanOutReportV1>;
};

test("the fan-out of every queried crate equals the independent model",()=>{
 const expected=model();
 for(const query of corpus.queries)expect(fanOutV1(metadata,query),query).toMatchObject(expected[query]!);
});

test("dev-only edges, non-members and unknown crates rebuild nothing",()=>{
 expect(fanOutV1(metadata,"value").dependents.map(row=>row.name)).not.toContain("probe");
 expect(fanOutV1(metadata,"outside").found).toBe(false);expect(fanOutV1(metadata,"missing").counts.dependents).toBe(0);
 expect(fanOutV1(metadata,"app").binaries).toEqual([{crate:"app",target:"app-cli"}]);
});

test("shared hubs are crates with enough dependents or a value or store name token",()=>{
 expect(fanOutSharedV1("semio-value",0)).toBe(true);expect(fanOutSharedV1("plain",FANOUT_POLICY_V1.sharedMinimumDependents)).toBe(true);expect(fanOutSharedV1("plain",FANOUT_POLICY_V1.sharedMinimumDependents-1)).toBe(false);expect(fanOutSharedV1("valuation",0)).toBe(false);
 expect(fanOutV1(metadata,"value").dependents.filter(row=>row.shared).map(row=>row.name)).toEqual(["core","store","mutations"]);
});

test("the report highlights the shared hubs first in both languages and refuses a foreign document",()=>{
 const report=fanOutV1(metadata,"value"),en=fanOutRenderV1(report,"en"),de=fanOutRenderV1(report,"de");
 expect(en.indexOf("Shared hubs")).toBeLessThan(en.indexOf("Other dependent crates"));expect(en).toContain("* store (1, 2)");expect(en).toContain("app-cli (app)");
 expect(de).toContain("Gemeinsame Knotenpunkte");expect(de).toContain("Neu gelinkte Binärdateien");expect(fanOutRenderV1(fanOutV1(metadata,"nope"),"de")).toContain("nicht im Workspace");
 expect(()=>fanOutParseV1("x")).toThrow("kein JSON");expect(()=>fanOutParseV1("{}")).toThrow("lacks");
});

test("progress is reported, a cancellation stops before the next step and the command reads a metadata file",async()=>{
 const stages:string[]=[],signal=new AbortController().signal;let cancel=-1;
 const ports=(read:()=>Promise<string>)=>({metadata:read,progress:(stage:string)=>{stages.push(stage);},check:()=>{if(stages.length===cancel)throw Error("cancelled");},signal});
 const report=await runFanOutV1("core",ports(async()=>JSON.stringify(metadata)));
 expect(stages).toEqual(["metadata","parse","fan-out"]);expect(report.counts.dependents).toBe(11);
 stages.length=0;cancel=1;
 await expect(runFanOutV1("core",ports(async()=>JSON.stringify(metadata)))).rejects.toThrow("cancelled");expect(stages).toEqual(["metadata"]);
 const out:string[]=[],written=new Map<string,string>();
 await runFanOutCommandV1(["--crate","core","--metadata","/m.json","--language","de","--file","/o.json"],{write:line=>out.push(line),writeText:async(path,text)=>{written.set(path,text);},readText:async()=>JSON.stringify(metadata),environment:{},root:"/r",runs:{cargo:async()=>{throw Error("no cargo");},progress:()=>{},check:()=>{},signal}});
 expect(out[0]).toContain("Neubau-Auffächerung von core");expect(JSON.parse(written.get("/o.json")!).crate).toBe("core");
});

test("the arguments are closed",()=>{
 expect(fanOutArgumentsV1(["--crate=value","--json"])).toMatchObject({crate:"value",json:true});
 for(const bad of [[],["--crate","a","--crate","b"],["--crate","a","--language","fr"],["--crate","a","--nope"],["--crate"]])expect(()=>fanOutArgumentsV1(bad)).toThrow(/\n/u);
 expect(fanOutOptionNamesV1().valued).toEqual(FANOUT_POLICY_V1.options.valued);
});
