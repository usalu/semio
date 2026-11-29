import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import texts from "../📖️texts/🔣️.json";
import corpus from "../🧫️fixtures/🔣️.json";
import {defaultGraphLawPortV1,formatGraphLawsV1,graphLawCyclesV1,graphLawEdgesV1,graphLawsV1,globsIntersectV1,readGraphLawWorldV1,runGraphLawsV1,type GraphLawEdgeV1,type GraphLawExecutorV1,type GraphLawPortV1,type GraphLawWorldV1} from "../🟦️.ts";

/** 🔁️ The three laws hold on authored worlds: the puzzle-shaped preparation cycle is found with the declaration of each edge, hidden outputs make no edge, outputs stay narrow, every half-added preparation step fails by name, and an independent Python oracle (exhaustive glob witnesses, its own Tarjan) returns the same verdicts. */
type CorpusCaseV1={id:string;description:string;world:GraphLawWorldV1;executor?:Record<string,string[]>;expected:{edges:string[];cycles:{component:string[];length:number}[];outputs:string[];preparation:string[]}};
const readCases=():readonly CorpusCaseV1[]=>{const check=new Ajv({strict:true,allErrors:true});check.addSchema(schema,"laws");const valid=check.compile<{cases:readonly CorpusCaseV1[]}>({$ref:"laws#/definitions/Corpus"}),value:unknown=corpus;if(!valid(value))throw Error(JSON.stringify(valid.errors));return value.cases;};
const python=testPythonV1()??Bun.which("python3")??"python3",oracle=join(import.meta.dir,"🐍️oracle","🐍️.py"),cases=readCases();
const ask=(args:readonly string[]):unknown=>{const result=spawnSync(python,["-I",oracle,...args],{encoding:"utf8",maxBuffer:1<<28});if(result.status!==0)throw Error(result.stderr);return JSON.parse(result.stdout);};
const verdictOf=async(world:GraphLawWorldV1,rows?:Record<string,string[]>)=>{
 const edges=graphLawEdgesV1(world),cycles=graphLawCyclesV1(edges),fake:GraphLawExecutorV1=async step=>rows?.[step.id]??step.declared,report=await graphLawsV1(world,{executor:fake});
 return{edges:edges.map(edge=>`${edge.from}|${edge.to}|${edge.kind}`),cycles:cycles.map(cycle=>({component:[...cycle.component],length:cycle.edges.length})),outputs:report.findings.filter(finding=>finding.law==="outputs").map(finding=>`${finding.code}|${finding.subject}|${finding.other??""}`).sort(),preparation:report.findings.filter(finding=>finding.law==="preparation").map(finding=>`${finding.code}|${finding.subject}`).sort()};
};
const empty:GraphLawWorldV1={projects:[],namedInputs:{},dependencies:[],files:[],ignored:[],recipes:[],scripts:{}};

test("the corpus and the texts pass their closed schema, both languages carry the same placeholders and every expected code has a text",()=>{
 const ajv=new Ajv({strict:true,allErrors:true});ajv.addSchema(schema,"laws");
 const corpusValid=ajv.compile({$ref:"laws#/definitions/Corpus"}),textsValid=ajv.compile({$ref:"laws#/definitions/Texts"});
 expect(corpusValid(corpus),JSON.stringify(corpusValid.errors)).toBe(true);expect(textsValid(texts),JSON.stringify(textsValid.errors)).toBe(true);
 expect(textsValid({...texts,extra:1})).toBe(false);expect(corpusValid({cases:[{...cases[0],expected:{...cases[0]!.expected,edges:["broken"]}}]})).toBe(false);
 const rows=[...Object.values(texts.labels),...Object.values(texts.edges),...Object.values(texts.codes).flatMap(row=>[row.detail,row.fix])],holders=(text:string)=>[...text.matchAll(/<(\w+)>/gu)].map(match=>match[1]).sort();
 for(const row of rows){expect(row.en.trim()).toBe(row.en);expect(row.de.trim()).toBe(row.de);expect(row.en).not.toBe(row.de);expect(holders(row.de)).toEqual(holders(row.en));}
 const used=new Set(cases.flatMap(row=>[...row.expected.outputs,...row.expected.preparation].map(line=>line.split("|")[0]!)));used.add("cycle");
 for(const code of used)expect(texts.codes[code as keyof typeof texts.codes],code).toBeDefined();
});

test("glob intersection answers the classic cases",()=>{
 const yes:[string,string][]=[["a/**","a/b/c"],["**/x.ts","a/b/x.ts"],["a/*/c","a/b/*"],["**","a/b"],["a/**/b","a/b"],["*.ts","x.ts"],["a/?","a/b"]],no:[string,string][]=[["a/b","a/c"],["a/*.ts","a/x.json"],["a/*/c","a/c"],["a/?","a/bc"],["x/**","y/**"]];
 const shape=(text:string)=>text.split("/");for(const [a,b] of yes)expect(globsIntersectV1(shape(a),shape(b)),a+" ~ "+b).toBe(true);for(const [a,b] of no)expect(globsIntersectV1(shape(a),shape(b)),a+" ~ "+b).toBe(false);
});

test("every corpus world gives its expected edges, shortest cycles, narrow-output findings and preparation findings",async()=>{
 for(const row of cases){const verdict=await verdictOf(row.world,row.executor);expect(verdict,row.id).toEqual(row.expected);}
 expect(cases.some(row=>row.expected.cycles.length>0)&&cases.some(row=>row.expected.cycles.length===0)).toBe(true);
 for(const code of ["output-overlaps-output","output-wraps-inputs","output-parent-of-source","output-feeds-own-input"])expect(cases.some(row=>row.expected.outputs.some(line=>line.startsWith(code))),code).toBe(true);
 for(const code of ["script-missing","command-unregistered","target-missing","result-undeclared","result-mismatch"])expect(cases.some(row=>row.expected.preparation.some(line=>line.startsWith("preparation-"+code))),code).toBe(true);
});

test("the puzzle-shaped cycle names every edge with the file and key that creates it",()=>{
 const row=cases.find(item=>item.id==="puzzle-preparation-cycle")!,edges=graphLawEdgesV1(row.world),cycles=graphLawCyclesV1(edges);
 expect(cycles.length).toBe(1);const cycle=cycles[0]!;expect(cycle.edges.length).toBe(2);
 for(let at=0;at<cycle.edges.length;at++){const edge=cycle.edges[at]!,next=cycle.edges[(at+1)%cycle.edges.length]!;expect(edge.to).toBe(next.from);expect(edges.some(item=>item.from===edge.from&&item.to===edge.to&&item.kind===edge.kind)).toBe(true);expect(edge.declarations.length).toBeGreaterThan(0);}
 const keys=cycle.edges.flatMap(edge=>edge.declarations.map(item=>`${item.file} ${item.key}`));
 expect(keys).toContain("p/2d/Cargo.toml package.metadata.semio.preparation");expect(keys).toContain("p/2d/📋️project.json targets.graph-generate.inputs");
});

test("the independent Python oracle returns the verdicts of the laws on the whole corpus",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-graph-laws-")),file=join(directory,"corpus.json");
 try{
  writeFileSync(file,JSON.stringify(corpus));const answer=ask([file]) as Record<string,{edges:string[];cycles:{component:string[];length:number}[];outputs:string[];preparation:string[]}>;
  expect(Object.keys(answer).sort()).toEqual(cases.map(row=>row.id).sort());
  for(const row of cases){const actual=await verdictOf(row.world,row.executor);expect(answer[row.id],row.id).toEqual(actual);}
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("cycles and shortest cycles equal the oracle on seeded random graphs, and every printed cycle is a real chain",()=>{
 let seed=20261128;const next=():number=>{seed=(seed*1103515245+12345)%2147483648;return seed/2147483648;};
 const directory=mkdtempSync(join(tmpdir(),"semio-graph-laws-")),sets:GraphLawEdgeV1[][]=[];
 try{
  for(let round=0;round<40;round++){const size=3+Math.floor(next()*10),edges:GraphLawEdgeV1[]=[];for(let from=0;from<size;from++)for(let to=round<35?0:from+1;to<size;to++)if(next()<(round%3===0?0.12:0.25))edges.push({from:"n"+from,to:"n"+to,kind:"dependsOn",declarations:[{file:"f",key:"k"}]});sets.push(round<35?edges.filter(edge=>edge.from!==edge.to||next()<0.3):edges);}
  let cyclic=0;
  for(const [index,edges] of sets.entries()){
   const file=join(directory,`g${index}.json`);writeFileSync(file,JSON.stringify(edges));
   const expected=ask(["--edges",file]) as {component:string[];length:number}[],actual=graphLawCyclesV1(edges).map(cycle=>({component:[...cycle.component],length:cycle.edges.length}));
   expect(actual.sort((a,b)=>a.component[0]!<b.component[0]!?-1:1),`graph ${index}`).toEqual(expected.sort((a,b)=>a.component[0]!<b.component[0]!?-1:1));
   for(const cycle of graphLawCyclesV1(edges)){cyclic++;for(let at=0;at<cycle.edges.length;at++)expect(cycle.edges[at]!.to).toBe(cycle.edges[(at+1)%cycle.edges.length]!.from);expect(new Set(cycle.edges.map(edge=>edge.from)).size).toBe(cycle.edges.length);}
  }
  expect(cyclic).toBeGreaterThan(10);expect(sets.some(edges=>graphLawCyclesV1(edges).length===0)).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a preparation step is run once with its declared result, a faulty executor fails it by name, and an absent executor checks the declarations only",async()=>{
 const row=cases.find(item=>item.id==="preparation-complete")!,calls:string[]=[];
 const report=await graphLawsV1(row.world,{executor:async step=>{calls.push(step.id+"="+step.declared.join(","));return step.declared;}});
 expect(report.findings).toEqual([]);expect(calls).toEqual(["c/rust#graph-generate=c/gen"]);
 for(const published of [[],["c/gen","c/extra"],["c/other"]]){const bad=await graphLawsV1(row.world,{executor:async()=>published});expect(bad.findings.map(finding=>finding.code+"|"+finding.subject)).toEqual(["preparation-result-mismatch|c/rust#graph-generate"]);}
 expect((await graphLawsV1(row.world)).findings).toEqual([]);
 const controller=new AbortController();controller.abort();await expect(graphLawsV1(row.world,{signal:controller.signal})).rejects.toThrow();
});

test("blocking findings are the cycles and the errors in changed manifests; the others print as known",async()=>{
 const cyclic=cases.find(item=>item.id==="puzzle-preparation-cycle")!,wide=cases.find(item=>item.id==="overlapping-outputs")!;
 const a=await graphLawsV1(cyclic.world,{changed:[]}),b=await graphLawsV1(wide.world,{changed:[]}),c=await graphLawsV1(wide.world,{changed:["b/📋️project.json"]}),d=await graphLawsV1(wide.world);
 expect(a.blocking.map(finding=>finding.code)).toEqual(["cycle"]);expect(b.blocking).toEqual([]);expect(b.errors).toBe(3);
 expect(c.blocking.map(finding=>finding.subject+"~"+finding.other).sort()).toEqual(["a:t1~b:t2","b:t2~c:t3"]);
 expect(c.blocking.every(finding=>finding.declarations.some(item=>item.file==="b/📋️project.json"))).toBe(true);expect(c.blocking.length).toBe(2);expect(d.blocking.length).toBe(3);
});

test("the report prints in both languages when none is given, in one when it is, and says so when everything holds",async()=>{
 const report=await graphLawsV1(cases.find(item=>item.id==="puzzle-preparation-cycle")!.world,{now:(()=>{let tick=0;return()=>tick+=5;})()}),both=formatGraphLawsV1(report),en=formatGraphLawsV1(report,"en"),de=formatGraphLawsV1(report,"de");
 expect(report.millis).toBe(5);expect(en.length*2).toBe(both.length);expect(en.every(line=>both.includes(line))).toBe(true);expect(de.every(line=>both.includes(line))).toBe(true);
 expect(en[0]).toContain("Task dependency cycle: p/2d#graph-generate -> puzzle-2d-rs:graph-generate -> p/2d#graph-generate");expect(de[0]).toContain("Zyklus in den Task-Abhängigkeiten");
 expect(en.some(line=>line.includes("p/2d/Cargo.toml package.metadata.semio.preparation"))).toBe(true);expect(en.some(line=>line.startsWith("  Fix: "))).toBe(true);expect(de.some(line=>line.startsWith("  Abhilfe: "))).toBe(true);
 const clean=formatGraphLawsV1(await graphLawsV1(empty),"en");expect(clean[0]).toBe(texts.labels.clean.en);expect(clean.length).toBe(2);
 const known=formatGraphLawsV1(await graphLawsV1(cases.find(item=>item.id==="overlapping-outputs")!.world,{changed:[]}),"en");expect(known).toContain(texts.labels.outside.en);
});

test("the reader skips ticket and cache folders",()=>{
 const content:Record<string,string>={"x/📋️project.json":JSON.stringify({name:"x",targets:{}}),".🧬semio/t/📋️project.json":JSON.stringify({name:"t",targets:{}}),".cache/c/Cargo.toml":"[package]"};
 const {world}=readGraphLawWorldV1({list:()=>Object.keys(content),read:path=>content[path],ignored:()=>[],changed:()=>undefined});expect(world.projects.map(project=>project.name)).toEqual(["x"]);
});

test("the reader turns files into the declared tables: projects, path dependencies, recipes, registered commands and the ignore answer of every output probe",()=>{
 const content:Record<string,string>={
  "app/📋️project.json":JSON.stringify({name:"app",implicitDependencies:["other"],targets:{build:{dependsOn:["^build"],outputs:["{projectRoot}/dist/app.js","{workspaceRoot}/gen/**"],options:{command:"repo ./📜️script.ts build"}}}}),
  "other/📋️project.json":JSON.stringify({name:"other",targets:{}}),
  "broken/📋️project.json":"{",
  "app/Cargo.toml":'[package]\nname="app"\n[package.metadata.semio.preparation]\nscript = "📜️script.ts"\ncommand = ["graph-generate", "now"]\n[dependencies]\nlib = { path = "../lib", features=["x"] }\nserde = "1"\n[dependencies.mid]\npath = "../mid"\n[workspace.dependencies]\nzzz = { path = "../zzz" }\n',
  "app/📜️script.ts":'const router = new ScriptRouter(import.meta.dir).register("graph-generate", A).register("other", B);',
  "nx.json":JSON.stringify({namedInputs:{default:["{projectRoot}/**/*"]}}),
 },asked:string[][]=[],port:GraphLawPortV1={list:()=>Object.keys(content).sort(),read:path=>content[path],ignored:probes=>{asked.push([...probes]);return probes.filter(probe=>probe.startsWith("gen/"));},changed:()=>undefined};
 const {world,unreadable}=readGraphLawWorldV1(port);
 expect(unreadable).toEqual(["broken/📋️project.json"]);expect(world.projects.map(project=>project.name)).toEqual(["app","other"]);expect(world.projects[0]!.targets.build!.command).toBe("repo ./📜️script.ts build");
 expect(world.dependencies).toEqual([{from:"app",to:"lib",file:"app/Cargo.toml",key:"dependencies.lib"},{from:"app",to:"mid",file:"app/Cargo.toml",key:"dependencies.mid"}]);
 expect(world.recipes).toEqual([{manifest:"app/Cargo.toml",directory:"app",script:"📜️script.ts",command:["graph-generate","now"]}]);expect(world.scripts).toEqual({"app/📜️script.ts":["graph-generate","other"]});
 expect(world.namedInputs).toEqual({default:["{projectRoot}/**/*"]});expect(asked).toEqual([["app/dist/app.js/x","gen/x"]]);expect(world.ignored).toEqual(["gen/x"]);
});

const root=(()=>{let directory=import.meta.dir;for(;;){if(existsSync(join(directory,"📋️build-owners.json")))return directory;const parent=dirname(directory);if(parent===directory)return undefined;directory=parent;}})(),snapshotFile=process.env.SEMIO_GRAPH_LAWS_SNAPSHOT;
test.skipIf(!root||(!snapshotFile&&!existsSync(join(root,".git"))))("the real declared tables: no task cycle, every recipe is run by a fake executor that publishes its declared result, and every finding is named in both languages",async()=>{
 const snapshot=snapshotFile?JSON.parse(readFileSync(snapshotFile,"utf8")) as {files:string[];ignored:string[]}:undefined,base=defaultGraphLawPortV1(root!);
 const port:GraphLawPortV1=snapshot?{...base,list:()=>snapshot.files,ignored:probes=>probes.filter(probe=>snapshot.ignored.includes(probe))}:base;
 const {world,unreadable}=readGraphLawWorldV1(port),edges=graphLawEdgesV1(world),ran:string[]=[],report=await graphLawsV1(world,{executor:async step=>{ran.push(step.id);return step.declared;}});
 expect(unreadable).toEqual([]);expect(world.projects.length).toBeGreaterThan(1000);expect(edges.length).toBeGreaterThan(0);expect(report.findings.filter(finding=>finding.law==="cycle").map(finding=>finding.subject)).toEqual([]);
 const directory=mkdtempSync(join(tmpdir(),"semio-graph-laws-"));try{const file=join(directory,"edges.json");writeFileSync(file,JSON.stringify(edges.map(edge=>({from:edge.from,to:edge.to}))));expect(ask(["--edges",file])).toEqual([]);}finally{rmSync(directory,{recursive:true,force:true});}
 expect(report.findings.some(finding=>finding.code==="preparation-result-mismatch")).toBe(false);expect(new Set(ran).size).toBe(ran.length);
 for(const finding of report.findings)expect(texts.codes[finding.code as keyof typeof texts.codes],finding.code).toBeDefined();
 const full=await runGraphLawsV1(root!,{port});expect(full.findings.length).toBe((await graphLawsV1(world)).findings.length+unreadable.length);
});
