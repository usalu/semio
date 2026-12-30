/** 🩺️ Law: before its overlay is built a landing looks at the live tree for tool findings, imports without a target and manifests that never arrived; a gap the changeset does not close ends it with file, missing target and namer; a check that cannot run says so and never passes.
 * @see ../../🩺️live-gaps/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../../🩺️live-gaps/🧬️schema/🔣️.json" with {type:"json"};
import policy from "../../🩺️live-gaps/🔣️.json" with {type:"json"};
import landPolicy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunV1} from "../../🧭️flow/🟦️.ts";
import {LAND_TOOLS_ROOT_V1} from "../../🔬️gates/🧰️tool-check/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const module_=()=>import("../../🩺️live-gaps/🟦️.ts");
const write=(root:string,files:Readonly<Record<string,string>>)=>{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}};
const scratch=(run:(root:string,folder:string)=>Promise<void>)=>async()=>{const folder=mkdtempSync(join(tmpdir(),"semio-live-gaps-"));try{write(join(folder,"live"),fixture.tree);await run(join(folder,"live"),folder);}finally{rmSync(folder,{recursive:true,force:true});}};
const changeset=(row:(typeof fixture)["cases"][number]):LandChangesetV1=>{const written=row.write as Record<string,string>;return {stage:{version:1,id:"gap",lane:"T1",title:"gap",bases:{},deletes:row.delete},entries:[...Object.keys(written).map(path=>({path,op:"write" as const,base:null,after:"1".repeat(64),area:"none"})),...row.delete.map(path=>({path,op:"delete" as const,base:"1".repeat(64),after:null,area:"none"}))],bytes:new Map(Object.entries(written).map(([path,text])=>[path,new TextEncoder().encode(text)]))};};
const listed=(root:string)=>async()=>Object.keys(fixture.tree).filter(path=>path.endsWith("Cargo.toml"));
const nothing={entries:[],bytes:new Map<string,Uint8Array>()};
const imports=async(root:string,folder:string,change:Pick<LandChangesetV1,"entries"|"bytes">=nothing,now?:number)=>(await module_()).landImportGapsV1({root,changeset:change,rules:fixture.rules,cache:join(folder,"index"),...now===undefined?{}:{now}});
const found=async(root:string,folder:string)=>{const {landManifestGapsV1}=await module_();return [...(await imports(root,folder)).blocking,...await landManifestGapsV1(root,listed(root),fixture.manifests)];};

test("an import that only the stage's own bytes hold is no gap of the live tree: the dangling-imports gate judges it",scratch(async(root,folder)=>{
 const bytes=new Map([["lib/own.ts",Buffer.from("import {x} from \"./absent.ts\";\nexport const own=x;\n")]]),change={entries:[{path:"lib/own.ts",op:"write" as const,base:null,after:"1".repeat(64),area:"none"}],bytes};
 const report=await imports(root,folder,change);
 expect([...report.blocking,...report.older].filter(gap=>gap.file==="lib/own.ts")).toEqual([]);
}));

test("every module the checks import is there, the default tool check among them",()=>{
 const source=join(import.meta.dir,"..","..","🩺️live-gaps","🟦️.ts"),specifiers=[...readFileSync(source,"utf8").matchAll(/(?:from\s*|import\(\s*)"(\.{1,2}\/[^"]+)"/gu)].map(match=>match[1]!);
 expect(specifiers.filter(specifier=>!existsSync(join(dirname(source),specifier)))).toEqual([]);
});

test("the policy follows its schema, the fixture agrees with the independent oracle",()=>{
 expect(new Ajv({strict:false}).validate(schema,policy)).toBe(true);
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

test("every import without a target of a recently changed source and every manifest that never arrived is found with its namer",scratch(async(root,folder)=>{
 expect((await found(root,folder)).map(gap=>[gap.kind,gap.file,gap.target])).toEqual(fixture.gaps);
}));

const R="🧰️framework/🛍️products/🦑️repo";
/** A moment between the two halves of a tree: what was written before it is older than the window, what after it is not. */
const between=async(late:()=>void):Promise<number>=>{await Bun.sleep(60);const at=Date.now();await Bun.sleep(60);late();return at+fixture.rules.changedWithinHours*3_600_000;};

test("an older gap is listed and does not block, a recently changed source blocks, by change time",scratch(async(root,folder)=>{
 const [first,second]=fixture.gaps,now=await between(()=>write(root,{[second![1]!]:fixture.tree[second![1] as keyof typeof fixture.tree]}));
 const old=new Date(Date.now()-48*3_600_000);utimesSync(join(root,second![1]!),old,old);
 const report=await imports(root,folder,nothing,now);
 expect(report.blocking.map(gap=>gap.file)).toEqual([second![1]!]);
 expect(report.older.map(gap=>gap.file)).toEqual([first![1]!]);
}));

test("an older gap blocks when the changeset runs into it: its own file, what it imports, or a test it selects",scratch(async(root,folder)=>{
 write(root,{[R+"/m/🟦️.ts"]:"export const m=1;\n",[R+"/m/🧪️tests/🟦️.ts"]:'import {test} from "bun:test";\nimport "../🟦️.ts";\nimport "./helper.ts";\n',[R+"/m/🧪️tests/helper.ts"]:'import "./lost.json";\n'});
 const now=await between(()=>{}),written=(path:string,text:string)=>({entries:[{path,op:"write" as const,base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([[path,new TextEncoder().encode(text)]])});
 const names=async(change:Pick<LandChangesetV1,"entries"|"bytes">)=>(await imports(root,folder,change,now)).blocking.map(gap=>gap.target);
 expect(await names(written("lib/other.ts","export {};\n"))).toEqual([]);
 expect(await names(written(R+"/m/🟦️.ts","export const m=2;\n"))).toEqual([R+"/m/🧪️tests/lost.json"]);
 expect(await names(written(R+"/new.ts",'import "./a.ts";\n'))).toEqual([fixture.gaps[0]![2]!]);
 expect((await names(written(fixture.gaps[1]![1]!,fixture.tree[fixture.gaps[1]![1] as keyof typeof fixture.tree]))).sort()).toEqual([fixture.gaps[1]![2]!]);
}));

/** The two ways the replica installs a file: it clones the blob and touches the clone, or it renames a copy it staged earlier, which keeps the time it was staged. */
test("a file the replica installs counts as recently changed, also a staged copy that keeps its old modification time",scratch(async(root,folder)=>{
 const {copyVerifiedV1}=await import("../../../../../🤝️shared-worktree/📒️journal/🟦️.ts"),text='import "./never-arrived.ts";\n',sha=createHash("sha256").update(text).digest("hex");
 const blob=join(folder,"blob"),old=new Date(Date.now()-72*3_600_000),before=Date.now();
 writeFileSync(blob,text);utimesSync(blob,old,old);
 const install=async(name:string,staged:boolean)=>{
  const temporary=join(folder,name);
  expect(await copyVerifiedV1(blob,temporary,sha,{sync:true,mode:0o644,clone:true})).toBe("ok");
  if(staged)utimesSync(temporary,old,old);
  renameSync(temporary,join(root,R+"/"+name+".ts"));
  return statSync(join(root,R+"/"+name+".ts"));
 };
 const cloned=await install("cloned",false),kept=await install("kept",true);
 expect(cloned.mtimeMs).toBeGreaterThanOrEqual(before-1000);
 expect(kept.mtimeMs).toBeLessThan(before-24*3_600_000);
 expect(kept.ctimeMs).toBeGreaterThanOrEqual(before-1000);
 expect((await imports(root,folder)).blocking.map(gap=>gap.file)).toEqual(expect.arrayContaining([R+"/cloned.ts",R+"/kept.ts"]));
}));

test("older gaps are one visible line with count and first names in both languages, and the full list is logged",scratch(async(root,folder)=>{
 const {landLiveGapsV1}=await module_(),log=join(folder,"logs","older.txt");
 write(root,Object.fromEntries(["x","y","z"].map(name=>[R+"/old-"+name+".ts",'import "./missing-'+name+'.ts";\n'])));
 const now=await between(()=>{});
 for(const [language,words] of [["en","older gaps, not judged: 5"],["de","ältere Lücken, nicht beurteilt: 5"]] as const){
  const said:string[]=[],open=await landLiveGapsV1({root,changeset:changeset(fixture.cases[0]!),environment:{TMPDIR:folder},language,notice:line=>{said.push(line);},log},{tool:async()=>({findings:[]}),now:()=>now,rules:{...policy,imports:fixture.rules,manifests:{roots:[]}}});
  expect(open).toEqual([]);
  const line=said.filter(found=>found.includes(words));
  expect(line).toHaveLength(1);
  expect(line[0]!.split(" -> ")).toHaveLength(1+fixture.rules.named);
  expect(line[0]).toContain(log);
  expect(readFileSync(log,"utf8").trim().split("\n")).toHaveLength(5);
 }
}),60_000);

for(const row of fixture.cases)test(row.name,scratch(async(root,folder)=>{
 const {landGapClosedV1}=await module_(),change=changeset(row);
 expect((await found(root,folder)).filter(gap=>landGapClosedV1(gap,change.entries,change.bytes)).map(gap=>gap.target).sort()).toEqual([...row.closed].sort());
}));

const lines=async(root:string,row:(typeof fixture)["cases"][number],language:"en"|"de",tool:()=>Promise<{findings:readonly never[]}>)=>{
 const {landLiveGapsV1}=await module_(),said:string[]=[];
 const open=await landLiveGapsV1({root,changeset:changeset(row),environment:{},language,notice:line=>{said.push(line);}},{tool,rules:{...policy,imports:fixture.rules,manifests:{roots:["crates/x/Cargo.toml"]}}});
 return {open,said};
};

test("an open gap ends the landing with file, target and namer; a check that cannot run says so in both languages",scratch(async root=>{
 for(const [language,missing,notRun,ended] of [["en","names","NOT RUN","nothing was built"],["de","nennt","NICHT GELAUFEN","nichts wurde gebaut"]] as const){
  const {open,said}=await lines(root,fixture.cases[0]!,language,async()=>{throw Error("there is no last good tool list");});
  expect(open.join("\n")).toContain("crates/x/Cargo.toml "+missing+" nowhere/y/Cargo.toml");
  expect(open.at(-1)).toContain(ended);
  expect(said.find(line=>line.includes(notRun))).toContain("there is no last good tool list");
 }
}));

test("a tool finding of the live tree ends the landing unless the tree with the changeset no longer has it",scratch(async root=>{
 const finding={kind:"missing-target",path:"tools/t.ts",line:2,target:"tools/u.ts",reason:"no file"};
 for(const [closes,count] of [[false,1],[true,0]] as const){
  const {landLiveGapsV1}=await module_(),views:string[]=[];
  const open=await landLiveGapsV1({root,changeset:changeset(fixture.cases[0]!),environment:{},language:"en",notice:()=>{}},{tool:async run=>{const staged=new TextDecoder().decode(run.view!.read("lib/a.ts")??new Uint8Array())!=="";views.push(staged?"staged":"live");return {findings:closes&&staged?[]:[finding]};},rules:{...policy,imports:{...fixture.rules,roots:[]},manifests:{roots:[]}}});
  expect(views).toEqual(["live","staged"]);
  expect(open.length).toBe(count===0?0:2);
 }
}));

test("a landing ends on a live gap before it builds an overlay, goes on when it closes the gap, and a checkout without repo tools is not asked",scratch(async(_root,folder)=>{
 for(const [closes,tools,status] of [[false,true,"refused"],[true,true,"checked"],[false,false,"checked"]] as const){
  const root=join(folder,"flow-"+closes+tools,"live"),stage=join(folder,"flow-"+closes+tools,"stage"),said:string[]=[];
  write(root,{"tsconfig.json":"{}","package.json":"{}","landings.md":"# landings\n","lib/a.ts":"export const a=1;\n",...tools?{[LAND_TOOLS_ROOT_V1+"/a.ts"]:"import \"./gone.ts\";\n"}:{}});
  mkdirSync(join(root,"locks"),{recursive:true});
  const limits={...landPolicy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...landPolicy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...landPolicy.landings,file:"../landings.md"},overlay:{...landPolicy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:[],inputs:[],mirrors:{}},gates:{...landPolicy.gates,affected:false}} as unknown as LandPolicyV1;
  const staged=closes?LAND_TOOLS_ROOT_V1+"/gone.ts":"lib/a.ts";
  landCheckoutV1(root,stage,[staged],{lane:"T1",title:"Test landing"},root,limits);write(join(stage,"tree"),{[staged]:"export const a=2;\n"});
  let compiled=0;
  const result=await landRunV1(root,{mode:"check",directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language:"en",environment:{}},{running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>{compiled++;return {passed:true,lines:[]};},tests:async()=>({passed:true,lines:[]}),cacheDirectory:join(folder,"cache-"+closes+tools),notice:line=>{said.push(line);}},limits);
  expect(result.status,String([closes,tools,result.reason])).toBe(status);
  if(status==="refused"){expect(result.reason).toContain(LAND_TOOLS_ROOT_V1+"/a.ts names "+LAND_TOOLS_ROOT_V1+"/gone.ts");expect(said.filter(line=>line.includes("overlay"))).toEqual([]);expect(compiled).toBe(0);}
  expect(said.some(line=>line.includes("library imports of the live tree"))).toBe(tools);
 }
}),60_000);
