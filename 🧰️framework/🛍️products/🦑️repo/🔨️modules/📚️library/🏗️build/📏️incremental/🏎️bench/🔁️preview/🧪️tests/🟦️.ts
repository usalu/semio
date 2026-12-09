/** 🔁️ Contract: a profile reduces to time per declared phase and a series of runs to the median and slowest cycle with the time attributed per phase exactly as an independent Python model says; the cycle edits only a private stage (never the live file), every run is a new no-op edit, a failed run is reported and a cancellation stops after the run in flight.
 * @see ../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{PREVIEW_PHASES_V1,PREVIEW_POLICY_V1,PREVIEW_SCENARIOS_V1,previewEditV1,previewObserveV1,previewPhaseOfV1,previewRenderV1,previewSchemaV1,previewSelectV1,previewSummaryV1,type PreviewObservationV1,type PreviewSampleV1,type PreviewSummaryV1} from"../🟦️.ts";
import{previewArgumentsV1,previewOptionNamesV1,runPreviewCommandV1}from"../⌨️command/🟦️.ts";
import{previewCallV1,previewStageV1,runPreviewV1,type PreviewCallV1,type PreviewPortsV1,type PreviewRunV1}from"../🏃️runner/🟦️.ts";
import corpus from"./🔣️.json";

const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1();
const model=()=>{
 expect(python,"python3 is required for the independent model").toBeTruthy();
 return JSON.parse(Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),join(here,"..","🧬️schema","🔣️.json"),join(here,"🔣️.json")]).stdout.toString()) as {observe:PreviewObservationV1[];summary:PreviewSummaryV1[]};
};
const profile=(rows:Record<string,number>)=>{let at=0;return JSON.stringify({version:1,unit:"ms",pid:1,timeOrigin:1000,rows:Object.entries(rows).map(([phase,duration],index)=>{const row={id:index+1,depth:0,phase,start:at,duration};at+=duration;return row;})});};

type Fake=Readonly<{ports:PreviewPortsV1;calls:PreviewCallV1[];files:Map<string,string>;removed:string[];progress:string[];written:Map<string,string>}>;
function fake(runs:readonly PreviewRunV1[],options:{cancelAfter?:number}={}):Fake{
 const calls:PreviewCallV1[]=[],files=new Map<string,string>([["/root/editor.ts","editor\n"],["/root/schema.json","{}\n"]]),removed:string[]=[],progress:string[]=[],written=new Map<string,string>(),controller=new AbortController();let spawned=0,folder=0;
 const ports:PreviewPortsV1={
  async spawn(call){calls.push(call);const done=runs[Math.min(spawned++,runs.length-1)]!;return done;},
  async readText(path){const text=files.get(path);if(text===undefined)throw Error("missing "+path);return text;},
  async writeText(path,text){written.set(path,text);},
  async workspace(){return `/work/${++folder}`;},
  async remove(path){removed.push(path);},
  sha256:text=>"h"+text.length,
  progress:stage=>{progress.push(stage);},
  check:()=>{if(options.cancelAfter!==undefined&&spawned>=options.cancelAfter)throw Error("cancelled");},
  clock:()=>"2026-12-02T00:00:00.000Z",
  host:()=>({cpus:8,memoryMb:16384,loadPerCore:0.1}),
  signal:controller.signal
 };
 return {ports,calls,files,removed,progress,written};
}
const request={root:"/root",executable:"bun",project:"@x/editor:preview",files:{"--editor-file":"editor.ts","--schema-file":"schema.json"},scenarios:"all" as const,runs:3,environment:{PATH:"/bin",SEMIO_FLEET_X:"1",SEMIO_SECRET:"no"}};

test("a profile reduces to the declared phases like the independent model",()=>{
 const expected=model().observe;
 corpus.observe.forEach((row,index)=>{
  const seen=previewObserveV1(row.documents as never,row.wall);
  expect(seen.wallMs).toBe(expected[index]!.wallMs);expect(seen.processes).toBe(expected[index]!.processes);expect(seen.phases).toEqual(expected[index]!.phases);
 });
});

test("the attribution table equals the independent model, including failed runs and all-failed series",()=>{
 const expected=model().summary;
 corpus.summary.forEach((row,index)=>expect(previewSummaryV1(row.samples as unknown as PreviewSampleV1[])).toEqual(expected[index]!));
 const ajv=new Ajv({strict:false});ajv.addSchema(previewSchemaV1,"s");const check=ajv.getSchema("s#/definitions/Sample")!;
 for(const sample of corpus.summary[0]!.samples)expect(check(sample)).toBe(true);
});

test("the phase table is closed and linking wins over compilation for a link phase",()=>{
 expect(PREVIEW_PHASES_V1.map(row=>row.id as string).sort()).toEqual([...previewSchemaV1.definitions.Phase.enum].sort());
 expect(previewPhaseOfV1("cargo.link")).toBe("linking");expect(previewPhaseOfV1("cargo.build")).toBe("compilation");expect(previewPhaseOfV1("leases.wait")).toBe("admission");expect(previewPhaseOfV1("zzz.x")).toBe("other");
});

test("each run edits a new private stage, never the live file, and is removed afterwards",async()=>{
 const run=fake([{exit:0,wallMs:100,stderr:profile({"cargo.build":60})}]),report=await runPreviewV1(request,run.ports);
 expect(report.results.map(row=>row.scenario)).toEqual(["editor-only","shared-schema"]);
 expect(run.calls.length).toBe(6);expect(run.removed.length).toBe(6);
 expect(run.files.get("/root/editor.ts")).toBe("editor\n");
 const edited=[...run.written].filter(([path])=>path.startsWith("/work/1/tree/")||path.startsWith("/work/2/tree/")||path.startsWith("/work/3/tree/"));
 expect(edited.map(([,text])=>text)).toEqual(["editor\n\n","editor\n\n\n","editor\n\n\n\n"]);
 expect(run.written.get("/work/1/base/h7")).toBe("editor\n");
 expect(JSON.parse(run.written.get("/work/1/stage.json")!).bases).toEqual({"editor.ts":"h7"});
 expect(report.results[0]!.summary.rows.find(row=>row.phase==="compilation")!.medianMs).toBe(60);
 expect(report.results[0]!.summary.medianWallMs).toBe(100);
});

test("the call builds a private proof overlay with the profile on and only declared variables",()=>{
 const call=previewCallV1(request,"/work/1");
 expect(call.args.slice(1,5)).toEqual(["repo","land","proof","/work/1"]);
 expect(call.args.at(-1)).toBe("@x/editor:preview");expect(call.args).toContain("--");
 expect(call.env[PREVIEW_POLICY_V1.profileVariable]).toBe("json");expect(call.env.SEMIO_FLEET_X).toBe("1");expect(call.env.SEMIO_SECRET).toBeUndefined();
});

test("a failed run is reported with its reason and stops the series, a cancellation stops after the run in flight",async()=>{
 const failing=fake([{exit:0,wallMs:50,stderr:profile({"cargo.build":30})},{exit:1,wallMs:20,stderr:"error: boom\n"}]),report=await runPreviewV1({...request,scenarios:["editor-only"]},failing.ports),result=report.results[0]!;
 expect(result.status).toBe("ran");expect(result.reason).toBe("exit 1: error: boom");expect(result.summary.failed).toBe(1);expect(failing.removed.length).toBe(2);
 const cancelled=fake([{exit:0,wallMs:10,stderr:""}],{cancelAfter:1});
 await expect(runPreviewV1({...request,scenarios:["editor-only"]},cancelled.ports)).rejects.toThrow("cancelled");
 expect(cancelled.calls.length).toBe(1);expect(cancelled.progress).toEqual(["editor-only:1/3"]);
 const none=fake([{exit:3,wallMs:5,stderr:""}]),bad=await runPreviewV1({...request,scenarios:["editor-only"]},none.ports);
 expect(bad.results[0]!.status).toBe("failed");expect(bad.results[0]!.summary.medianWallMs).toBeNull();
});

test("scenarios are chosen by their file option and refused in both languages when incomplete",()=>{
 expect(previewSelectV1({"--editor-file":"a"},"all").map(row=>row.scenario.id)).toEqual(["editor-only"]);
 expect(()=>previewSelectV1({"--editor-file":"a"},["shared-schema"])).toThrow("braucht");
 expect(()=>previewSelectV1({},"all")).toThrow("Mindestens");
 expect(()=>previewSelectV1({},["nope"])).toThrow("Unbekanntes Szenario");
 expect(PREVIEW_SCENARIOS_V1.length).toBe(2);expect(previewEditV1("a",2)).toBe("a\n\n");
});

test("the arguments are closed and the report renders in both languages",async()=>{
 expect(previewArgumentsV1(["--project","p:t","--editor-file=e.ts","--runs","2","--language=de"])).toMatchObject({project:"p:t",runs:2,language:"de",scenarios:"all"});
 for(const bad of [[],["--project","p","--project","q"],["--project","p","--runs","0"],["--project","p","--runs","21"],["--project","p","--language","fr"],["--project","p","--nope"]])expect(()=>previewArgumentsV1(bad)).toThrow(/\n/u);
 expect(previewOptionNamesV1().valued).toEqual(PREVIEW_POLICY_V1.options.valued);
 const run=fake([{exit:0,wallMs:100,stderr:profile({"cargo.build":60,"cargo.link":20})}]),out:string[]=[];
 const report=await runPreviewCommandV1(["--project","@x/editor:preview","--editor-file","editor.ts","--language","de","--file","/out/r.json"],{write:line=>out.push(line),writeText:async(path,text)=>{run.written.set(path,text);},environment:{},root:"/root",executable:"bun",runs:run.ports});
 expect(out[0]).toContain("Änderung bis Vorschau");expect(out[0]).toContain("Kompilieren | 60");expect(out[0]).toContain("Linken | 20");
 expect(JSON.parse(run.written.get("/out/r.json")!).results.length).toBe(1);
 expect(previewRenderV1(report,"en")).toContain("Edit to preview");expect(previewRenderV1(report,"en")).toContain("Linking | 20");
 const stage=fake([]);await previewStageV1("/s","f.ts","a","b",stage.ports);expect([...stage.written.keys()].sort()).toEqual(["/s/base/h1","/s/stage.json","/s/tree/f.ts"]);
});
