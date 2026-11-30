import {afterAll,expect,test} from "bun:test";
import {appendFileSync,copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {GRAPH_READ_CODE_SCOPE_V1} from "../../../../🪪️read-identity/🟦️.ts";
import {IMPLEMENTATION_COMPONENTS_V1,assembleByLanguageV1,componentVectorV1,implementationOfV1,implementationsOfV1,movedComponentsV1} from "../🟨️.mjs";
import {createComponentWatchesV1} from "../🟦️.ts";

const ORACLE=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const folder=()=>{const path=mkdtempSync(join(tmpdir(),"components-"));scratch.push(path);return path;};
const hex=(seed:number)=>{let state=seed>>>0||1;return Array.from({length:64},()=>{state=Math.imul(state,1664525)+1013904223>>>0;return(state>>>28).toString(16);}).join("");};
const vectorOf=(seed:number)=>Object.fromEntries(Object.keys(IMPLEMENTATION_COMPONENTS_V1.components).map((name,at)=>[name,hex(seed*31+at)]));
const write=(root:string,name:string,text:string)=>{const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);return path;};

test("implementation ids equal the CPython oracle for every language over random vectors, and a component outside a language's list never moves that language",async()=>{
 const directory=folder(),vectors=Array.from({length:60},(_,at)=>vectorOf(at+1)),script=join(directory,"o.py");copyFileSync(ORACLE,script);
 writeFileSync(join(directory,"languages.json"),JSON.stringify(IMPLEMENTATION_COMPONENTS_V1.languages));writeFileSync(join(directory,"vectors.json"),JSON.stringify(vectors));
 const child=Bun.spawn(["python3","-I",script,join(directory,"languages.json"),join(directory,"vectors.json"),join(directory,"out.json")],{stdout:"pipe",stderr:"pipe"});
 expect(await child.exited).toBe(0);
 const expected=JSON.parse(readFileSync(join(directory,"out.json"),"utf8"));
 vectors.forEach((vector,at)=>expect(implementationsOfV1(componentVectorV1(vector))).toEqual(expected[at]));
 const base=vectorOf(7),moved={...base,rust:hex(999)};
 expect(movedComponentsV1(base,moved)).toEqual(["rust"]);
 expect(implementationOfV1(moved,"node")).toBe(implementationOfV1(base,"node"));expect(implementationOfV1(moved,"other")).toBe(implementationOfV1(base,"other"));
 expect(implementationOfV1(moved,"rust")).not.toBe(implementationOfV1(base,"rust"));
 for(const shared of["analysis","closure","edges","facts"])for(const language of["rust","node","other"])expect(implementationOfV1({...base,[shared]:hex(5)},language)).not.toBe(implementationOfV1(base,language));
 expect(()=>implementationOfV1(base,"cobol")).toThrow();expect(()=>componentVectorV1({...base,rust:"zz"})).toThrow();expect(()=>componentVectorV1({facts:hex(1)})).toThrow();
});

test("a landing moves exactly the components whose import closure holds the edited file: a file outside every closure, or in an excluded folder, moves nothing",()=>{
 const library=folder(),components={facts:["facts.ts"],edges:["edges.ts"],rust:["rust.ts"]};
 write(library,"facts.ts",'import {shared} from "./shared.ts";export const facts=shared;');write(library,"shared.ts","export const shared=1;");
 write(library,"edges.ts",'import {shared} from "./shared.ts";import {svc} from "./resident/svc.ts";export const edges=shared+svc;');write(library,"resident/svc.ts","export const svc=2;");
 write(library,"rust.ts",'export const rust=3;');write(library,"unrelated.ts","export {};");
 const watches=createComponentWatchesV1({library,excluded:["resident/"],components}),relevant=(vector:Record<string,string>)=>vector;
 const first=watches.vector() as Record<string,string>;void relevant;
 expect(watches.files("facts").map(path=>path.replace(library+"/","")).sort()).toEqual(["facts.ts","shared.ts"]);
 appendFileSync(join(library,"unrelated.ts"),"// edit");appendFileSync(join(library,"resident/svc.ts"),"// edit");
 expect(watches.vector()).toEqual(first);
 appendFileSync(join(library,"rust.ts"),"// edit");
 const afterRust=watches.vector() as Record<string,string>;
 expect(Object.keys(afterRust).filter(name=>afterRust[name]!==first[name])).toEqual(["rust"]);
 appendFileSync(join(library,"shared.ts"),"// edit");
 const afterShared=watches.vector() as Record<string,string>;
 expect(Object.keys(afterShared).filter(name=>afterShared[name]!==afterRust[name]).sort()).toEqual(["edges","facts"]);
});

test("every declared entry of the live library resolves and has a non-empty import closure that contains the entry",()=>{
 const library=join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"),watches=createComponentWatchesV1({library,excluded:GRAPH_READ_CODE_SCOPE_V1.excluded});
 const vector=watches.vector();expect(Object.keys(vector).sort()).toEqual(Object.keys(IMPLEMENTATION_COMPONENTS_V1.components).sort());
 for(const[name,entries]of Object.entries(IMPLEMENTATION_COMPONENTS_V1.components)){
  const files=watches.files(name);expect(files.length).toBeGreaterThan(0);
  for(const entry of entries)expect(files).toContain(join(library,entry));
 }
 expect(new Set(Object.values(vector)).size).toBeGreaterThan(1);
});

test("assembling per language: a moved rust component stales the rust owners only",()=>{
 const base=vectorOf(3),moved={...base,rust:hex(77)},languageOf=(name:string)=>name.startsWith("r")?"rust":name.startsWith("n")?"node":"other";
 const record=(name:string,implementation:string)=>({name,implementation,id:name+implementation.slice(0,4)});
 const heads=new Map(["r1","r2","n1","o1"].map(name=>[name,[record(name,implementationOfV1(base,languageOf(name)))]]));
 const assemble=(names:readonly string[],implementation:string)=>{
  const chosen:any[]=[],stale:any[]=[];
  for(const name of names){const held=heads.get(name)!.find(row=>row.implementation===implementation);if(held)chosen.push(held);else stale.push({name,component:"implementation"});}
  return{chosen,stale,missing:[],generation:implementation+":"+chosen.map(row=>row.name)};
 };
 const names=["r1","r2","n1","o1"],before=assembleByLanguageV1({names,languageOf,vector:base,assemble}),after=assembleByLanguageV1({names,languageOf,vector:moved,assemble});
 expect([before.usable,before.total]).toEqual([4,4]);
 expect(after.chosen.map(row=>row.name)).toEqual(["n1","o1"]);expect(after.stale.map(row=>row.name)).toEqual(["r1","r2"]);expect([after.usable,after.total]).toEqual([2,4]);
 expect(after.generation).not.toBe(before.generation);expect(assembleByLanguageV1({names:[...names].reverse(),languageOf,vector:base,assemble}).generation).toBe(before.generation);
});
