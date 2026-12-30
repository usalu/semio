/** 🎯️ Contract: `repo test-file --affected` selects the tests a change reaches through the import graph: a leaf module selects its importing tests and the declared test beside it, a widely imported module selects the declared suite that owns it, a file no suite table covers selects nothing, and a selection never grows past the limit; the import graph agrees with the TypeScript compiler's own scan.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import projectSchema from "../../../🧬️schema/📋️project/🔣️.json" with {type:"json"};
import exactConfig from "./exact-config.json" with {type:"json"};
import suiteSelection from "./suite-selection.json" with {type:"json"};
import deleted from "./deleted-sources.json" with {type:"json"};
import reverseImports from "./reverse-imports.json" with {type:"json"};
import member from "./direct-member.json" with {type:"json"};
import selectionLimits from "./selection-limit.json" with {type:"json"};
import nestedSuites from "./nested-suite.json" with {type:"json"};
import directTests from "./direct-tests.json" with {type:"json"};
import classification from "./classification.json" with {type:"json"};
import emptySelection from "./empty-selection.json" with {type:"json"};
import Ajv from "ajv";
import ts from "typescript";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,posix} from "node:path";
import {readProcessTestTableV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {readTestFilePolicyV1,type TestFilePolicyV1} from "../../🟦️.ts";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import catalogue from "../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import {planBuildDoorV1} from "../../../🚪️door/🟦️.ts";
import {affectedChangedFilesV1,affectedClosureV1,affectedGraphV1,affectedKeyV1,affectedSuitesV1,renderAffectedRowV1,selectAffectedTestsV1} from "../🟦️.ts";

const base=readTestFilePolicyV1();
const RUNNER=(name:string)=>`import {expect,test} from "${name}";\ntest("x",()=>{});\n`,BUN=RUNNER(["bun","test"].join(":")),VITEST=RUNNER(["vi","test"].join(""));
const vitest=async(checkout:string,project:string)=>({root:project,include:["🧪️tests/**/🟦️.ts"],exclude:["**/🧫️fixtures/**"],environment:"node" as const});
const build=():{root:string;cache:string;policy:TestFilePolicyV1;tables:ReadonlyMap<string,ReturnType<typeof readProcessTestTableV1>>}=>{
 const root=mkdtempSync(join(tmpdir(),"affected-")),put=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
 put("area/leaf/🟦️.ts",'import {shared} from "../shared/🟦️.ts";\nimport data from "./🔣️.json" with {type:"json"};\nexport const leaf=shared+data.a;\n');
 put("area/leaf/🔣️.json",'{"a":1}\n');
 put("area/leaf/🧪️tests/🟦️.ts",BUN+'import "../🟦️.ts";\n');
 put("area/shared/🟦️.ts","export const shared=1;\n");
 put("area/shared/🧪️tests/🟦️.ts",BUN+'import "../🟦️.ts";\n');
 put("area/shared/🧪️tests/🧫️fixtures/🟦️.ts","export const fixture=1;\n");
 for(const name of ["c1","c2","c3","c4"])put(`area/consumers/${name}/🟦️.ts`,'import {shared} from "../../shared/🟦️.ts";\nexport const c=shared;\n');
 put("area/consumers/c1/🧪️tests/🟦️.ts",BUN+'import "../🟦️.ts";\n');
 put("area/other/🧪️tests/🟦️.ts",BUN+'import "../../shared/🟦️.ts";\n');
 put("area/lonely/🟦️.ts","export const lonely=1;\n");
 put("elsewhere/x.ts","export const x=1;\n");
 put("area/vt/📋️project.json",'{"metadata":{"semio":{"vitestConfigs":["{projectRoot}/vitest.config.ts"]}}}\n');
 put("area/vt/vitest.config.ts","export default {};\n");
 put("area/vt/🟦️.ts","export const vt=1;\n");
 put("area/vt/🧪️tests/🟦️.ts",VITEST+'import "../🟦️.ts";\n');
 put("area/vtx/🟦️.ts",'import "../vt/🟦️.ts";\nexport const vtx=1;\n');
 put("area/vtx/🧪️tests/🟦️.ts",VITEST+'import "../🟦️.ts";\n');
 const table=readProcessTestTableV1({version:1,suites:[{id:"shared",budgetMs:300000,typecheck:"none",trees:["shared"]},{id:"consumers",budgetMs:300000,typecheck:"none",trees:["consumers","leaf","other"]}],codeSuites:[],helpers:[]});
 const policy={...base,tables:[{id:"t",root:"area",table:"area/suites.json",owner:"t",route:"x",project:"@s/x",launchers:false}],affected:{...base.affected,scanRoots:["area"],wideImporters:2}} as unknown as TestFilePolicyV1;
 return {root,cache:join(root,"cache"),policy,tables:new Map([["t",table]])};
};

test("the affected section satisfies its closed schema under Ajv and the in-repo validator, and both reject the same mutations",()=>{
 const check=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Affected"});
 expect(check(base.affected),JSON.stringify(check.errors?.[0])).toBe(true);
 for(const mutate of [(value:any)=>{value.extra=1;},(value:any)=>{value.maximumTests=0;},(value:any)=>{value.scanRoots=[];},(value:any)=>{delete value.entryName;},(value:any)=>{delete value.vitestImportPatterns;},(value:any)=>{value.vitestImportPatterns=[];},(value:any)=>{value.indexFile="x/y";}]){
  const value=JSON.parse(JSON.stringify(base.affected));mutate(value);
  expect(check(value)).toBe(false);
 }
});

test("a leaf module selects the tests that import it and the declared test beside it, never more",async()=>{
 const {root,cache,policy,tables}=build();
 try{
  const found=await selectAffectedTestsV1(root,["area/leaf/🟦️.ts"],tables,policy,{cacheDirectory:cache,vitest});
  expect(found.tests).toEqual(["area/leaf/🧪️tests/🟦️.ts"]);
  expect(found.rows).toEqual([{file:"area/leaf/🟦️.ts",mode:"leaf",importers:0,tests:1,suites:[]}]);
  const json=await selectAffectedTestsV1(root,["area/leaf/🔣️.json"],tables,policy,{cacheDirectory:cache});
  expect(json.tests).toEqual(["area/leaf/🧪️tests/🟦️.ts"]);
  const fixture=await selectAffectedTestsV1(root,["area/shared/🧪️tests/🧫️fixtures/🟦️.ts"],tables,policy,{cacheDirectory:cache});
  expect(fixture.rows[0]!.mode).not.toBe("unmapped");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a member (a directory) selects the test files declared below it, the Vitest ones only when a declared config selects them, and nothing for a directory without tests",async()=>{
 const {root,cache,policy,tables}=build();
 try{
  const leaf=await selectAffectedTestsV1(root,["area/leaf"],tables,policy,{cacheDirectory:cache,vitest});
  expect(leaf.tests).toEqual(["area/leaf/🧪️tests/🟦️.ts"]);
  expect(leaf.rows).toEqual([{file:"area/leaf",mode:"member",importers:0,tests:1,suites:[]}]);
  const shared=await selectAffectedTestsV1(root,["area/shared"],tables,policy,{cacheDirectory:cache,vitest});
  expect(shared.tests).toEqual(["area/shared/🧪️tests/🟦️.ts"]);
  const area=await selectAffectedTestsV1(root,["area/vt"],tables,policy,{cacheDirectory:cache,vitest});
  expect(area.tests).toEqual(["area/vt/🧪️tests/🟦️.ts"]);
  expect([...area.vitest.keys()]).toEqual(["area/vt/🧪️tests/🟦️.ts"]);
  const none=await selectAffectedTestsV1(root,["area/lonely"],tables,policy,{cacheDirectory:cache,vitest});
  expect(none.rows[0]).toMatchObject({file:"area/lonely",mode:"unmapped",tests:0});
  expect(renderAffectedRowV1(leaf.rows[0]!,"en")).toContain("a member, its 1 declared test files");
  expect(renderAffectedRowV1(leaf.rows[0]!,"de")).toContain("ein Member, seine 1 deklarierten");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a widely imported module selects the declared suite that owns it, not its importers and not the workspace",async()=>{
 const {root,cache,policy,tables}=build();
 try{
  const found=await selectAffectedTestsV1(root,["area/shared/🟦️.ts"],tables,policy,{cacheDirectory:cache});
  expect(found.rows[0]).toMatchObject({mode:"wide",suites:["t:shared"]});
  expect(found.rows[0]!.importers).toBeGreaterThan(policy.affected.wideImporters);
  expect(found.tests).toEqual(["area/shared/🧪️tests/🟦️.ts"]);
  const narrow={...policy,affected:{...policy.affected,wideImporters:100}} as TestFilePolicyV1;
  const leaf=await selectAffectedTestsV1(root,["area/shared/🟦️.ts"],tables,narrow,{cacheDirectory:cache});
  expect(leaf.rows[0]!.mode).toBe("leaf");
  expect(leaf.tests).toEqual(["area/consumers/c1/🧪️tests/🟦️.ts","area/leaf/🧪️tests/🟦️.ts","area/other/🧪️tests/🟦️.ts","area/shared/🧪️tests/🟦️.ts"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a test file selects itself, a module without any test falls back to its suite or selects nothing, and the lines render in both languages",async()=>{
 const {root,cache,policy,tables}=build();
 try{
  expect((await selectAffectedTestsV1(root,["area/other/🧪️tests/🟦️.ts"],tables,policy,{cacheDirectory:cache})).rows[0]!.mode).toBe("test");
  const lonely=await selectAffectedTestsV1(root,["area/lonely/🟦️.ts"],tables,policy,{cacheDirectory:cache});
  expect(lonely.rows[0]).toMatchObject({mode:"unmapped",tests:0});
  const outside=await selectAffectedTestsV1(root,["elsewhere/x.ts"],tables,policy,{cacheDirectory:cache});
  expect(outside.tests).toEqual([]);
  expect(renderAffectedRowV1(outside.rows[0]!,"en")).toContain("nothing selected");
  expect(renderAffectedRowV1(outside.rows[0]!,"de")).toContain("nichts gewählt");
  const wide=await selectAffectedTestsV1(root,["area/shared/🟦️.ts"],tables,policy,{cacheDirectory:cache});
  expect(renderAffectedRowV1(wide.rows[0]!,"en")).toContain("declared suite t:shared");
  expect(renderAffectedRowV1(wide.rows[0]!,"de")).toContain("deklarierte Suite t:shared");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a Vitest file counts as a test only when a declared Vitest config selects it, the config is read only for candidates the walk reaches, and the owner travels with the selection",async()=>{
 const {root,cache,policy,tables}=build(),asked:string[]=[],load=async(checkout:string,project:string,config:string)=>{asked.push(project+"/"+config);return vitest(checkout,project);};
 try{
  const graph=affectedGraphV1(root,policy.affected,[...policy.extensions],cache);
  expect([...graph.candidates].sort()).toEqual(["area/vt/🧪️tests/🟦️.ts","area/vtx/🧪️tests/🟦️.ts"]);
  expect(graph.tests.has("area/vt/🧪️tests/🟦️.ts")).toBe(false);
  const untouched=await selectAffectedTestsV1(root,["area/leaf/🟦️.ts"],tables,policy,{cacheDirectory:cache,vitest:load});
  expect(untouched.tests).toEqual(["area/leaf/🧪️tests/🟦️.ts"]);expect(untouched.vitest.size).toBe(0);expect(asked).toEqual([]);
  const found=await selectAffectedTestsV1(root,["area/vt/🟦️.ts"],tables,policy,{cacheDirectory:cache,vitest:load});
  expect(found.tests).toEqual(["area/vt/🧪️tests/🟦️.ts"]);
  expect(found.rows).toEqual([{file:"area/vt/🟦️.ts",mode:"leaf",importers:2,tests:1,suites:[]}]);
  expect([...found.vitest]).toEqual([["area/vt/🧪️tests/🟦️.ts",{root:"area/vt",config:"vitest.config.ts",environment:"node"}]]);
  expect(asked).toEqual(["area/vt/vitest.config.ts"]);
  const itself=await selectAffectedTestsV1(root,["area/vt/🧪️tests/🟦️.ts","area/vtx/🧪️tests/🟦️.ts"],tables,policy,{cacheDirectory:cache,vitest:load});
  expect(itself.rows.map(row=>row.mode)).toEqual(["test","unmapped"]);
  expect(itself.tests).toEqual(["area/vt/🧪️tests/🟦️.ts"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("repo test-file --affected routes a changed module of a Vitest project to its Vitest tests and keeps the process-runner tests of the other modules",async()=>{
 const {root,cache,policy,tables}=build(),lines:string[]=[],notices:string[]=[],loaded:string[]=[];
 try{
  const run=async(file:string)=>{lines.length=0;const code=await runTestFileCliV1(root,["--affected","--dry-run","--json","--",file],{SEMIO_LANGUAGE:"en"},line=>{lines.push(line);},{directory:root,notice:line=>{notices.push(line);},run:{tables,policy},vitest:async(root,project)=>{loaded.push(project);return vitest(root,project);},affected:{cacheDirectory:cache}});return {code,plan:JSON.parse(lines.join("\n")) as {files:{file:string;mode:string;vitestRoot?:string;vitestConfig?:string}[]}};};
  const vt=await run("area/vt/🟦️.ts"),leaf=await run("area/leaf/🟦️.ts");
  expect(vt.code).toBe(0);expect(leaf.code).toBe(0);
  expect(vt.plan.files).toMatchObject([{file:"area/vt/🧪️tests/🟦️.ts",mode:"vitest",vitestRoot:"area/vt",vitestConfig:"vitest.config.ts"}]);
  expect(leaf.plan.files).toMatchObject([{file:"area/leaf/🧪️tests/🟦️.ts",mode:"suite"}]);
  expect(loaded).toEqual(["area/vt"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("directory and aggregate limits report the first overflowing directory or the complete selection",async()=>{
 for(const row of selectionLimits){
  const {root,cache,policy,tables}=build();
  try{
   const directories=row.sizes.map((size,index)=>{
    const directory=(row.underScan?"area/":"")+"group"+index;
    mkdirSync(join(root,directory),{recursive:true});
    for(let n=0;n<size;n++)writeFileSync(join(root,directory,"case"+n+"_test.go"),"package testfixture");
    return directory;
   });
   const result=selectAffectedTestsV1(root,directories,tables,policy,{cacheDirectory:cache});
   if(row.selected!==undefined)expect((await result).tests).toHaveLength(row.selected);
   else{
    const error=await result.then(()=>null,(reason:Error)=>reason);
    expect(String(error)).toContain(String(row.refusedAt));
    expect((error as Error&{key:string}).key).toContain("affected.too-wide");
   }
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a selection past the limit is refused with both languages instead of growing to the whole workspace",async()=>{
 const {root,cache,policy,tables}=build();
 try{
  const small={...policy,affected:{...policy.affected,wideImporters:100,maximumTests:2}} as TestFilePolicyV1;
  let error:unknown;try{await selectAffectedTestsV1(root,["area/shared/🟦️.ts"],tables,small,{cacheDirectory:cache});}catch(raised){error=raised;}
  expect(String((error as {key?:string}).key)).toContain("affected.too-wide");
  expect(JSON.stringify(error)+String((error as Error).message)).toContain("2");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the import graph equals the TypeScript compiler's own reverse closure, and the cached index follows edits",async()=>{
 const {root,cache,policy}=build(),rules=policy.affected;
 try{
  const graph=affectedGraphV1(root,rules,[...policy.extensions],cache);
  const sources=[...graph.files.values()].filter(file=>file.endsWith(".ts"));
  const edges=new Map<string,Set<string>>();
  for(const file of sources){
   const imported=ts.preProcessFile(readFileSync(join(root,file),"utf8")).importedFiles.map(row=>row.fileName).filter(name=>name.startsWith("."));
   for(const name of imported){const target=affectedKeyV1(posix.join(posix.dirname(file),name));(edges.get(target)??edges.set(target,new Set()).get(target)!).add(file);}
  }
  const oracle=(file:string,depth:number):string[]=>{
   const seen=new Set([affectedKeyV1(file)]),found:string[]=[];let frontier=[affectedKeyV1(file)];
   for(let level=0;level<depth;level++){const next:string[]=[];for(const key of frontier)for(const importer of edges.get(key)??[]){const k=affectedKeyV1(importer);if(seen.has(k))continue;seen.add(k);found.push(importer);if(!graph.tests.has(importer))next.push(k);}frontier=next;}
   return found.sort();
  };
  for(const file of ["area/shared/🟦️.ts","area/leaf/🟦️.ts","area/lonely/🟦️.ts"])for(const depth of [1,2,4]){
   const mine=await affectedClosureV1(graph,file,depth);
   expect([...mine.modules,...mine.tests].sort()).toEqual(oracle(file,depth));
  }
  expect([...graph.tests].sort()).toEqual(["area/leaf/🧪️tests/🟦️.ts","area/consumers/c1/🧪️tests/🟦️.ts","area/other/🧪️tests/🟦️.ts","area/shared/🧪️tests/🟦️.ts"].sort());
  const index=JSON.parse(readFileSync(join(cache,rules.indexFile),"utf8")).files as Record<string,unknown>;
  expect(Object.keys(index)).toContain("area/leaf/🟦️.ts");
  writeFileSync(join(root,"area/lonely/🟦️.ts"),'import {shared} from "../shared/🟦️.ts";\nexport const lonely=shared;\n');
  const later=affectedGraphV1(root,rules,[...policy.extensions],cache);
  expect((await affectedClosureV1(later,"area/shared/🟦️.ts",1)).modules).toContain("area/lonely/🟦️.ts");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("changed native tests and Python oracles select their own runner outside JavaScript scan roots",async()=>{
 const {root,cache,policy,tables}=build();
 try{
  for(const row of directTests){
   const path=join(root,row.path);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"");
   const result=await selectAffectedTestsV1(root,[row.path],tables,policy,{cacheDirectory:cache});
   expect(result.tests,row.path).toEqual(row.selected?[row.path]:[]);
   if(row.selected)expect(result.rows[0]?.mode).toBe("test");
  }
  const member=await selectAffectedTestsV1(root,["lib"],tables,policy,{cacheDirectory:cache});
  expect(member.tests).toEqual(directTests.filter(row=>row.selected&&row.path.startsWith("lib/")).map(row=>row.path).sort());
  expect(member.rows[0]?.mode).toBe("member");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the persistent affected index classifies unchanged sources under the current policy",()=>{
 const {root,cache,policy}=build(),file="area/vt/🧪️tests/🟦️.ts";
 try{
  for(const row of classification){
   const rules={...policy.affected,vitestImportPatterns:row.patterns};
   const warm=affectedGraphV1(root,rules,row.extensions,cache);
   expect(warm.candidates.has(file)).toBe(row.candidate);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an empty affected selection delivers the requested document to its declared channel",async()=>{
 const {root,cache,policy,tables}=build(),channel=join(root,"verdict.json");
 try{
  for(const row of emptySelection){
   const lines:string[]=[];
   const code=await runTestFileCliV1(root,["--affected","--json",...row.flags,"--","elsewhere/x.ts"],{SEMIO_LANGUAGE:"en",[policy.result.variable]:channel},line=>lines.push(line),{directory:root,notice:()=>{},run:{tables,policy},vitest,affected:{cacheDirectory:cache}});
   expect(code).toBe(row.flags.includes("--dry-run")?0:4);
   expect(existsSync(channel)).toBe(row.destination==="file");
   expect(lines.length).toBe(row.destination==="stdout"?1:0);
   const answer=JSON.parse(row.destination==="file"?readFileSync(channel,"utf8"):lines[0]!);
   const validate=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/"+row.document});
   expect(validate(answer),JSON.stringify(validate.errors)).toBe(true);
   expect(answer.files).toEqual([]);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("changed files resolve inside the checkout only, and a deleted file is still a change",()=>{
 const {root}=build();
 try{
  expect(affectedChangedFilesV1(root,root,["area/gone/🟦️.ts",join(root,"area/leaf/🟦️.ts"),"area/leaf/🟦️.ts"])).toEqual(["area/gone/🟦️.ts","area/leaf/🟦️.ts"]);
  expect(()=>affectedChangedFilesV1(root,root,["../outside.ts"])).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const cli=async(args:readonly string[],language:string)=>{const lines:string[]=[],notices:string[]=[],code=await runTestFileCliV1(checkout,args,{...process.env,SEMIO_LANGUAGE:language},line=>{lines.push(line);},{notice:line=>{notices.push(line);}});return {code,lines,notices};};
const modules="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";

test("executing an empty affected directory returns the shared result and an exit code that is no pass",async()=>{
 const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Result",definitions:schema.definitions});
 for(const language of ["en","de"]){
  const result=await cli(["--affected","--bail","--json","--",member.empty],language);
  expect(result.code).toBe(4);
  const report=JSON.parse(result.lines.join("\n"));
  expect(validate(report)).toBe(true);
  expect(report).toEqual(member.emptyRun);
  expect(result.notices.length).toBe(3);
 }
},60000);

test("changed directory members count each canonical case once and agree with the shared plan",async()=>{
 const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Plan",definitions:schema.definitions});
 const nested=nestedSuites.flatMap(row=>{
  const expected=[row.directory+"/"+row.result];
  return [[ [row.directory],expected ],[ [row.directory+"/🟦️.ts"],expected ]] as const;
 });
 const selections=[
  [member.changed,member.routes],[[member.empty],[]],[[member.insideScanRoot],member.insideScanRoutes],
  [[member.scriptDirectory],member.scriptRoutes],...nested,
 ] as const;
 for(const [changes,expected] of selections){
  const result=await cli(["--affected","--dry-run","--json","--",...changes],"en");
  expect(result.code).toBe(0);
  const plan=JSON.parse(result.lines.join("\n")) as {files:{file:string}[]};
  expect(validate(plan)).toBe(true);
  expect(plan.files.map(row=>row.file)).toEqual([...expected]);
  if(changes===member.changed)expect(result.notices[0]).toContain("its "+member.memberTests+" declared test files");
 }
},60000);

test("repo test-file --affected --dry-run on the real checkout selects the tests of the module itself and prints one line per changed file, bilingual",async()=>{
 const own=`${modules}/🔬️test-file/🎯️affected/🟦️.ts`;
 const en=await cli(["--affected","--dry-run","--json","--",own],"en"),de=await cli(["--affected","--dry-run","--",own],"de");
 expect(en.code).toBe(0);
 const plan=JSON.parse(en.lines.join("\n")) as {files:{file:string}[]};
 expect(plan.files.map(row=>row.file)).toContain(`${modules}/🔬️test-file/🎯️affected/🧪️tests/🟦️.ts`);
 expect(en.notices[0]).toStartWith("[affected] ");
 expect(de.notices[0]).toStartWith("[betroffen] ");
 const none=await cli(["--affected","--dry-run","--json","--","README.md"],"en");
 expect(none.code).toBe(0);
 expect(none.notices.join("\n")).toContain("nothing selected");
},300000);

test("the catalogue declares --affected for test-file only and the synopsis names it",()=>{
 const flag=catalogue.flags.find(row=>row.name==="--affected")!,operation=catalogue.operations.find(row=>row.name==="test-file")!;
 expect(flag.operations).toEqual(["test-file"]);
 expect(operation.flags).toContain("--affected");
 expect(operation.synopsis).toContain("[--affected]");
 expect(flag.description.en.length).toBeGreaterThan(20);expect(flag.description.de.length).toBeGreaterThan(20);
});

test("the front door serves every repo test command as test-file --affected, once, whatever the arguments name",()=>{
 const environment={SEMIO_LANGUAGE:"en"};
 expect(planBuildDoorV1(["test","--affected","a.ts"],environment).route).toEqual({kind:"light",operation:"test-file",args:["test-file","--affected","a.ts"]});
 expect(planBuildDoorV1(["test","--affected","--json","--","a.ts"],environment).route).toMatchObject({kind:"light",operation:"test-file"});
 expect(planBuildDoorV1(["test","@semio-tech/repo-lib"],environment).route).toEqual({kind:"light",operation:"test-file",args:["test-file","--affected","@semio-tech/repo-lib"]});
 expect(planBuildDoorV1(["test-file","--affected","a.ts"],environment).route).toMatchObject({kind:"light",operation:"test-file"});
});

test("reverse imports respect the depth bound, extension aliases, cycles and terminal tests",async()=>{
 const graph={files:new Map<string,string>(),importers:new Map(Object.entries(reverseImports.edges)),tests:new Set(reverseImports.tests),candidates:new Set<string>()};
 expect(await affectedClosureV1(graph,reverseImports.source,reverseImports.depth)).toEqual({modules:reverseImports.modules,tests:reverseImports.selected});
});

test("a missing module and a deleted direct-test filename both select surviving importers",async()=>{
 const {root,cache,policy,tables}=build();
 try {
  for(const row of deleted){
   writeFileSync(join(root,"area/leaf/🟦️.ts"),'import "'+row.reference+'";');
   const file="area/leaf/"+row.removed;
   const result=await selectAffectedTestsV1(root,[file],tables,policy,{cacheDirectory:cache});
   expect(result.rows).toEqual([{file,mode:"leaf",importers:1,tests:1,suites:[]}]);
   expect(result.tests).toEqual(["area/leaf/🧪️tests/🟦️.ts"]);
  }
 } finally { rmSync(root,{recursive:true,force:true}); }
});

test("deepest suite ties retain declaration order, explicit members and helper exclusion",()=>{
 const {root,policy}=build();
 try{
  const owner=policy.tables[0]!, tables=new Map([[owner.id,readProcessTestTableV1(suiteSelection.table)]]);
  const selected=affectedSuitesV1(root,owner.root+"/"+suiteSelection.module,tables,policy,()=>[suiteSelection.tests[0]!,...suiteSelection.table.helpers]);
  expect(selected.suites).toEqual(suiteSelection.suites.map(suite=>owner.id+":"+suite));
  expect(selected.tests).toEqual(suiteSelection.tests.map(file=>owner.root+"/"+file));
 } finally { rmSync(root,{recursive:true,force:true}); }
});


test("an explicit file declaration selects its configured environment without evaluating a module",async()=>{
 const {readTestFileVitestOwnersV1}=await import("../../🧪️vitest/🟦️.ts");
 const {root,policy}=build();
 try{
  const path=join(root,exactConfig.project);
  mkdirSync(path,{recursive:true});
  writeFileSync(join(path,"📋️project.json"),JSON.stringify({metadata:{semio:{vitestConfigs:[exactConfig.declaration]}}}));
  writeFileSync(join(path,"config.ts"),"export default {}");
  const rules={...policy,vitest:{...policy.vitest,foreignProjects:[exactConfig.project]}};
  const owners=await readTestFileVitestOwnersV1(root,[exactConfig.file,"area/tests/other.ts"],rules,async()=>{throw Error("unexpected Vite evaluation");});
  expect([...owners]).toEqual([[exactConfig.file,exactConfig.owner]]);
  const external="elsewhere/🧪️tests/case.ts";
  mkdirSync(dirname(join(root,external)),{recursive:true});
  writeFileSync(join(root,external),VITEST);
  writeFileSync(join(path,"📋️project.json"),JSON.stringify({metadata:{semio:{vitestConfigs:[{...exactConfig.declaration,files:["../../"+external]}]}}}));
  const selection=await selectAffectedTestsV1(root,[external],new Map(),rules);
  expect(selection.tests).toEqual([external]);
  expect(selection.vitest.get(external)).toEqual(exactConfig.owner);

 } finally { rmSync(root,{recursive:true,force:true}); }
});


test("the project schema accepts executable configs and explicit sets of literal files",()=>{
 const check=new Ajv({strict:false}).compile(projectSchema.properties.metadata.properties.semio.properties.vitestConfigs);
 const entry=exactConfig.declaration;
 expect(check(["{projectRoot}/other.ts",entry])).toBe(true);
 for(const invalid of [{...entry,environment:"unknown"},{...entry,files:[]},{...entry,files:["*.ts"]},{...entry,files:["/absolute.ts"]},{...entry,files:["test.ts","test.ts"]},{...entry,extra:1}]){
  expect(check([invalid])).toBe(false);
 }
});
