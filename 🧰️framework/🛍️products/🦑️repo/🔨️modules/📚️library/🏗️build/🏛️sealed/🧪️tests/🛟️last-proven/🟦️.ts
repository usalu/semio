/** 🛟️ Contract: files the checks refuse fall back to their last proven bytes, the rest of the closure is promoted, and the fallback is a fixed point (a file that needs the new bytes of another is new or old together with it). Vectors are language-agnostic; the result is compared with an independent brute-force search over every subset of files held back (the smallest consistent hold-back set must equal the fallback's).
 * @see ../../📤️promotion/🛟️last-proven/🟦️.ts */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{heldBackDiagnosticLinesV1}from"../../📤️promotion/🟦️.ts";
import{testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import diagnosticCases from"./diagnostics.json"with{type:"json"};
import{lastProvenFallbackV1}from"../../📤️promotion/🛟️last-proven/🟦️.ts";
import vectors from"./vectors.json"with{type:"json"};

type Row=readonly[string,readonly string[]];
const file=(path:string,[text,imports]:Row)=>({path,sha256:text,bytes:()=>Buffer.from(text),imports:Object.fromEntries(imports.map(target=>[target,target]))});
const rowsOf=(files:readonly{path:string;bytes:()=>Buffer}[])=>{
 const texts=new Map(files.map(row=>[row.path,row.bytes().toString("utf8")]));
 return files.filter(row=>{const text=texts.get(row.path)!;if(text.includes("BROKEN"))return true;const need=/needs (\w+)/u.exec(text)?.[1];return need!==undefined&&!(texts.get(need)??"").includes("gives");});
};
const isRow=(value:unknown):value is Row=>Array.isArray(value)&&value.length===2&&typeof value[0]==="string"&&Array.isArray(value[1])&&value[1].every(item=>typeof item==="string");
const rowsOfVector=(rows:Readonly<Record<string,unknown>>):Record<string,Row>=>Object.fromEntries(Object.entries(rows).map(([path,row]):[string,Row]=>{if(!isRow(row))throw Error(path);return [path,row];}));
const build=(rows:Record<string,Row>)=>Object.entries(rows).map(([path,row])=>file(path,row));

for(const vector of vectors.cases)test(vector.name,()=>{
 const result=lastProvenFallbackV1(build(rowsOfVector(vector.candidate)),build(rowsOfVector(vector.proven)),rowsOf);
 if(vector.held===null){expect(result).toBeUndefined();return;}
 expect(result?.held).toEqual(vector.held);
 expect(Object.fromEntries(result!.files.map(row=>[row.path,row.bytes().toString("utf8")]))).toEqual(vector.files as Record<string,string>);
});

test("the held-back set is the smallest consistent one (independent brute force)",()=>{
 const proven=build({a:["gives",[]],b:["ok",["a"]],c:["ok",["b"]],d:["ok",[]]}),candidate=build({a:["BROKEN",[]],b:["new needs a",["a"]],c:["new needs b",["b"]],d:["fine",[]]});
 const paths=candidate.map(row=>row.path),found=lastProvenFallbackV1(candidate,proven,rowsOf)!;
 let best:string[]|undefined;
 for(let mask=0;mask<1<<paths.length;mask++){
  const held=paths.filter((_,index)=>mask>>index&1),files=candidate.flatMap(row=>held.includes(row.path)?[proven.find(old=>old.path===row.path)!]:[row]);
  if(rowsOf(files).length===0&&(best===undefined||held.length<best.length))best=held;
 }
 expect(found.held).toEqual(best!);
});

test("held-back validation details are bounded and retain exact locations",()=>{
 const db=new Database(":memory:");
 try{const sql=db.query("SELECT '[implementation] ' || json_extract(value,'$.path') || ':' || json_extract(value,'$.line') || ':' || json_extract(value,'$.column') || ' ' || json_extract(value,'$.message') AS line FROM json_each(?1) WHERE CAST(key AS INTEGER) < ?2 ORDER BY CAST(key AS INTEGER)");
 const expected=sql.all(JSON.stringify(diagnosticCases.rows),diagnosticCases.limit).map((row:any)=>row.line);expected.push('[implementation] '+(diagnosticCases.rows.length-diagnosticCases.limit)+' more file(s)');
 expect(expected).toEqual(diagnosticCases.lines);expect(heldBackDiagnosticLinesV1(diagnosticCases.rows,{...testPolicyV1,maximumBlockedRows:diagnosticCases.limit})).toEqual(diagnosticCases.lines);
 }finally{db.close();}
});

test("a syntax error is held back at its last proven bytes in the capture and located like a third-party parser locates it",async()=>{
 const{mkdtempSync,mkdirSync,writeFileSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),ts=(await import("typescript")).default;
 const{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedHeldV1}=await import("../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts");
 const{syntaxRowsOfSnapshotV1}=await import("../../📤️promotion/🟦️.ts"),cases=(await import("./syntax-held.json",{with:{type:"json"}})).default.cases;
 for(const row of cases){
  const root=mkdtempSync(join(tmpdir(),"held-"));
  try{
   mkdirSync(join(root,"tool"));writeFileSync(join(root,"package.json"),'{"name":"workspace","workspaces":["tool"]}');writeFileSync(join(root,"📋️project.json"),"{}");
   writeFileSync(join(root,"tool/entry.ts"),'import"./helper.ts";export const e=1;');
   for(const[path,text]of Object.entries(row.live))writeFileSync(join(root,path),text);
   for(const path of["tool/other.ts"])writeFileSync(join(root,path),"export const o=1;");
   const proven=new Map(Object.entries(row.proven).map(([path,text])=>[path,Buffer.from(text)] as const));
   const run=captureNxAuthorizerSourcesV1(root,"tool/entry.ts",new AbortController().signal,{installed:true,proven:path=>proven.get(path)});
   if(row.held===null){await expect(run,row.name).rejects.toThrow(/Unexpected/u);continue;}
   const captured=await run,held=nxAuthorizerCapturedHeldV1(captured),bytes=nxAuthorizerCapturedBytesV1(captured);
   expect([...held.keys()].sort(),row.name).toEqual(row.held);
   for(const[path,text]of Object.entries(row.captured))expect(Buffer.from(bytes.get(path)!).toString("utf8"),row.name).toBe(text);
   const[path]=row.held,live=Buffer.from(held.get(path!)!),found=syntaxRowsOfSnapshotV1([{path:path!,bytes:()=>live}]),parsed=ts.createSourceFile(path!,live.toString("utf8"),ts.ScriptTarget.Latest,true) as unknown as{parseDiagnostics:{start:number}[]},place=ts.getLineAndCharacterOfPosition(ts.createSourceFile(path!,live.toString("utf8"),ts.ScriptTarget.Latest,true),parsed.parseDiagnostics[0]!.start);
   expect(found[0],row.name).toMatchObject({path,line:row.line,column:row.column});
   expect(place.line+1,"third-party parser agrees on the line").toBe(row.line);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a file the sealed Node loader cannot compile is held back at its last proven bytes, named with the V8 error in both languages, although bun's syntax check admits it",async()=>{
 const{readFileSync,rmSync,writeFileSync}=await import("node:fs"),{join}=await import("node:path"),{resolveSealedImplementationV1,syntaxRowsOfSnapshotV1}=await import("../../📤️promotion/🟦️.ts"),{readSealedPointerV1,sealedEntryOfV1}=await import("../../🟦️.ts");
 const{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,labelOfTextV1,makeFixtureWorkspaceV1}=await import("../🧫️fixtures/🟦️.ts"),cases=(await import("./strict-held.json",{with:{type:"json"}})).default;
 const root=makeFixtureWorkspaceV1("A"),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),notices:string[]=[],load=async()=>({ok:true as const,milliseconds:1});
 const run=(extra:Record<string,unknown>={})=>resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,environment:{SEMIO_LANGUAGE:undefined,LC_ALL:undefined,LANG:undefined},write:text=>notices.push(text),load,...extra});
 try{
  await run();const before=readSealedPointerV1(entry)!.digest;
  writeFileSync(join(root,cases.path),cases.live);writeFileSync(join(root,"tool/data.json"),'{"x":2}');notices.length=0;
  expect(syntaxRowsOfSnapshotV1([{path:cases.path,bytes:()=>Buffer.from(cases.live)}]),"bun's syntax check admits it").toEqual([]);
  const staged=await run({stage:true});
  expect(staged.status).toBe("staged");expect(readSealedPointerV1(entry)!.digest).toBe(before);expect(labelOfTextV1(staged.text)).toBe("A");
  const said=notices.join("");
  expect(said).toContain("held back");for(const text of cases.notices)expect(said).toContain(text);
  expect((JSON.parse(readFileSync(join(entry.directory,"held.json"),"utf8")) as{rows:{path:string}[]}).rows.map(row=>row.path)).toEqual([cases.path]);
 }finally{rmSync(root,{recursive:true,force:true});}
},120_000);
