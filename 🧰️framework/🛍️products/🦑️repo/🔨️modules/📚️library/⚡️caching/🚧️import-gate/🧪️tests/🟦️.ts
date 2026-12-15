import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,sep} from "node:path";
import ts from "typescript";
import {guardedImports} from "../../../🏗️build/🧮️task-model/🔎️module-references/🧪️tests/🔭️oracle/🟦️.ts";
import {ImportClosureRefusedV1,importClosureGateV1,type ImportClosurePortV1} from "../🟦️.ts";
import {reportBoundaryErrorV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import {nxBuildEngineClosureOfV1,nxBuildEngineSourceFileV1} from "../../../🟨️.mjs";
import cases from "./🧫️fixtures/🔣️cases.json" with {type:"json"};

/** 🚧️ Contract: for every language-agnostic fixture closure the gate's verdict, importer and missing file equal those of the TypeScript compiler's module resolution (the third-party oracle); a failure names importer, import and last editor in en and de; an unchanged closure skips the walk and an edit walks again; a landing import is waited for; cancellation rejects.
 * @see ./🧫️fixtures/🔣️cases.json */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const make=(files:Readonly<Record<string,string|undefined>>)=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"import-gate-"))),root=join(base,"tree");scratch.push(base);
 for(const [path,text] of Object.entries(files)){if(text===undefined)continue;mkdirSync(join(root,dirname(path)),{recursive:true});writeFileSync(join(root,path),text);}
 return {root,state:join(base,"state")};
};
const walk=(root:string,entries:readonly string[],base:string,counter?:{walks:number}):ImportClosurePortV1=>({root,files:()=>{if(counter)counter.walks++;return nxBuildEngineClosureOfV1({root,entries:entries.map(entry=>join(root,entry)),memoDirectory:join(base,"memo")}).files;}});
const quick={milliseconds:30,maximumMilliseconds:200},author={at:"2026-01-01T00:00:00.000Z",author:"Peer"};
const lastChange=()=>author;

const ignoreRules=readFileSync(new URL("../../../../../../../../.gitignore",import.meta.url),"utf8").split("\n").flatMap(line=>/^\*\*\/([^*/]+)\/\s*$/u.exec(line)?.[1]??[]);
const ignored=(path:string)=>dirname(path).split(sep).some(part=>part.includes("generated")&&ignoreRules.includes(part));

function oracle(root:string,entries:readonly string[]):{importer:string;missing:string}|undefined{
 const options:ts.CompilerOptions={moduleResolution:ts.ModuleResolutionKind.Bundler,module:ts.ModuleKind.ESNext,allowImportingTsExtensions:true,resolveJsonModule:true},seen=new Set<string>(),pending=entries.map(entry=>join(root,entry));
 while(pending.length){
  const path=pending.pop()!;if(seen.has(path))continue;seen.add(path);if(path.endsWith(".json"))continue;
  const text=readFileSync(path,"utf8"),guarded=guardedImports(text),total=new Map<string,number>(),imported=ts.preProcessFile(text,true,true).importedFiles;
  for(const row of imported)total.set(row.fileName,(total.get(row.fileName)??0)+1);
  for(const row of imported){
   const resolved=ts.resolveModuleName(row.fileName,path,options,ts.sys).resolvedModule?.resolvedFileName;
   if(resolved===undefined&&guarded.get(row.fileName)===total.get(row.fileName))continue;
   if(resolved===undefined&&ignored(join(dirname(path),row.fileName)))continue;
   if(resolved===undefined)return {importer:relative(root,path).split("\\").join("/"),missing:relative(root,join(dirname(path),row.fileName)).split("\\").join("/")};
   pending.push(resolved);
  }
 }
 return undefined;
}

for(const row of cases){
 test("fixture: "+row.name,async()=>{
  const {root,state}=make(row.files),base=dirname(root),sink:string[]=[];
  const expected=oracle(root,row.entries);
  expect(expected===undefined?"passed":"failed").toBe(row.expect.state);
  const outcome=await importClosureGateV1({root,closure:walk(root,row.entries,base),quiet:quick,heartbeatMilliseconds:10,lastChange,stateRoot:state,write:line=>sink.push(line)});
  expect(outcome.state).toBe(row.expect.state);
  if(row.expect.state==="failed"){
   expect([outcome.importer,outcome.missing]).toEqual([expected!.importer,expected!.missing]);
   expect([outcome.importer,outcome.missing]).toEqual([row.expect.importer,row.expect.missing]);
   expect(outcome.text).toContain("Import refused: "+row.expect.importer+" imports "+row.expect.missing);
   expect(outcome.text).toContain("Import abgelehnt: "+row.expect.importer+" importiert "+row.expect.missing);
   expect(outcome.text).toContain("by Peer");expect(outcome.text).toContain("von Peer");
  }
 });
}

test("an unchanged closure skips the walk; an edit walks again; a failed check leaves no stamp",async()=>{
 const {root,state}=make(cases[0]!.files),base=dirname(root),counter={walks:0},port=walk(root,cases[0]!.entries,base,counter);
 expect((await importClosureGateV1({root,closure:port,stateRoot:state})).state).toBe("passed");
 expect(counter.walks).toBe(1);
 expect((await importClosureGateV1({root,closure:port,stateRoot:state})).state).toBe("unchanged");
 expect(counter.walks).toBe(1);
 writeFileSync(join(root,"a.ts"),"export const a=2;\n");
 expect((await importClosureGateV1({root,closure:port,stateRoot:state})).state).toBe("passed");
 expect(counter.walks).toBe(2);
 rmSync(join(root,"types.ts"));
 const broken=await importClosureGateV1({root,closure:port,quiet:quick,heartbeatMilliseconds:10,lastChange,stateRoot:state});
 expect([broken.state,broken.missing]).toEqual(["failed","types.ts"]);
 const again=await importClosureGateV1({root,closure:port,quiet:quick,heartbeatMilliseconds:10,lastChange,stateRoot:state});
 expect(again.state).toBe("failed");
});

test("an import that lands while waiting passes; one that stays missing and quiet refuses",async()=>{
 const missing=cases[1]!,{root,state}=make(missing.files),base=dirname(root),sink:string[]=[];
 const landing=setTimeout(()=>{mkdirSync(join(root,"error"),{recursive:true});writeFileSync(join(root,"error/index.ts"),"export const e=1;\n");},60);
 const outcome=await importClosureGateV1({root,closure:walk(root,missing.entries,base),quiet:{milliseconds:5000,maximumMilliseconds:5000},heartbeatMilliseconds:20,lastChange,stateRoot:state,write:line=>sink.push(line)});
 clearTimeout(landing);
 expect(outcome.state).toBe("passed");
 expect(sink.some(line=>line.includes("waiting for a peer")&&line.includes("Warten"))).toBe(true);
 const {root:other,state:otherState}=make(missing.files);
 const refused=await importClosureGateV1({root:other,closure:walk(other,missing.entries,dirname(other)),quiet:quick,heartbeatMilliseconds:10,lastChange:()=>({at:"2026-01-01T00:00:00.000Z"}),stateRoot:otherState});
 expect(refused.state).toBe("failed");
 expect(refused.text).toContain("the author is not known");expect(refused.text).toContain("der Autor ist auf dieser Maschine unbekannt");
});

test("a failure that is no missing import is left to the graph read; cancellation rejects",async()=>{
 const {root,state}=make(cases[0]!.files);
 const odd:ImportClosurePortV1={root,files:()=>{throw Error("Private Nx engine source outside workspace");}};
 expect((await importClosureGateV1({root,closure:odd,stateRoot:state})).state).toBe("skipped");
 const controller=new AbortController();controller.abort(new Error("cancelled"));
 await expect(importClosureGateV1({root,closure:odd,signal:controller.signal,stateRoot:state})).rejects.toThrow("cancelled");
});

test("a refused gate is a typed refusal: its own text per language and a non-zero exit, never status 0 without output",async()=>{
 const refusing=cases.find(row=>row.expect.state==="failed")!,{root,state}=make(refusing.files),outcome=await importClosureGateV1({root,closure:walk(root,refusing.entries,dirname(root)),quiet:quick,heartbeatMilliseconds:10,lastChange,stateRoot:state});
 expect(outcome.state).toBe("failed");expect(outcome.texts!.en).toContain("Import refused: "+refusing.expect.importer);expect(outcome.texts!.de).toContain("Import abgelehnt: "+refusing.expect.importer);expect(outcome.text).toBe(outcome.texts!.en+" | "+outcome.texts!.de);
 for(const language of ["en","de"] as const){
  const lines:string[]=[],codes:number[]=[];reportBoundaryErrorV1(new ImportClosureRefusedV1(outcome.texts!),{environment:{SEMIO_LANGUAGE:language},osLanguages:()=>[],write:line=>lines.push(line),setExitCode:code=>codes.push(code)});
  expect(lines).toEqual([outcome.texts![language]]);expect(codes).toEqual([1]);
 }
});

test("inside a captured implementation an import resolves against its image, not the live tree",()=>{
 const {root}=make({"a.ts":"export const a=1;\n"}),owner=join(root,"a.ts"),image=join(root,"b.ts"),key="__semioCapturedReaderV1",box=globalThis as Record<string,unknown>;
 expect(()=>nxBuildEngineSourceFileV1(owner,"./b.ts")).toThrow("b.ts");
 Object.defineProperty(globalThis,key,{value:(name:string)=>name===image?Buffer.from("export const b=1;\n"):undefined,configurable:true});
 try{expect(nxBuildEngineSourceFileV1(owner,"./b.ts")).toBe(image);expect(()=>nxBuildEngineSourceFileV1(owner,"./c.ts")).toThrow("c.ts");}finally{delete box[key];}
});
