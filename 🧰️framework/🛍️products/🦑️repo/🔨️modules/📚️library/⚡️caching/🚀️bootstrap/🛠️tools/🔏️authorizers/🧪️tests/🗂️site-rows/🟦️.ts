/** 🗂️ Contract: the import sites of a file are derived once per content, never once per process. A fresh process reads them back from the per-workspace site row store, each row proven against the sha-256 of the bytes just read; a changed file, a torn store or a store written by other code answers like a capture without the store.
 * @see ../../🟦️.ts `scannedImportRowsV1`
 * @see ../../🧬️schema/🔣️.json `SiteRowStorePolicy` */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import ts from"typescript";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImportsV1,nxAuthorizerSiteRowsStatsV1,resetNxAuthorizerSiteRowsV1}from"../../🟦️.ts";
import{nxAuthorizerMemoFileV1}from"../../🧊️memo/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const tree:Readonly<Record<string,string>>={
 "package.json":'{"name":"site-rows","private":true}',
 "entry.ts":'import{a}from"./a.ts";import data from"./data.json"with{type:"json"};export const result=[a,data];',
 "a.ts":'import{b}from"./sub/b.ts";export const a=[b,()=>import("./lazy.ts")];',
 "lazy.ts":'export const lazy=1;',
 "sub/b.ts":'export const b=1;',
 "data.json":'{"data":true}',
};
const workspace=()=>{const area=mkdtempSync(join(tmpdir(),"site-rows-")),base=mkdtempSync(join(tmpdir(),"site-base-"));roots.push(area,base);for(const[name,text]of Object.entries(tree)){mkdirSync(dirname(join(area,name)),{recursive:true});writeFileSync(join(area,name),text);}return{area,base};};
const run=(area:string,base:string,tag:string)=>captureNxAuthorizerSourcesV1(area,"entry.ts",new AbortController().signal,{installed:true,memo:{file:nxAuthorizerMemoFileV1(base,area,"entry-"+tag+".ts",true)}});
const plain=(area:string)=>captureNxAuthorizerSourcesV1(area,"entry.ts",new AbortController().signal,{installed:true});

test("a fresh process derives no import sites for files it read before, and answers what a capture without the store answers",async()=>{
 const w=workspace();
 resetNxAuthorizerSiteRowsV1();
 const first=await run(w.area,w.base,"a"),after=nxAuthorizerSiteRowsStatsV1();
 expect(after.misses).toBeGreaterThan(0);
 resetNxAuthorizerSiteRowsV1();
 const second=await run(w.area,w.base,"b"),again=nxAuthorizerSiteRowsStatsV1();
 expect(again.misses,"nothing is scanned again").toBe(0);expect(again.hits).toBeGreaterThan(0);
 const oracle=await plain(w.area);
 expect(second.digest).toBe(first.digest);expect(second.digest).toBe(oracle.digest);
 expect(nxAuthorizerCapturedImportsV1(w.area,second)).toEqual(nxAuthorizerCapturedImportsV1(w.area,oracle));
 const expected=ts.preProcessFile(tree["a.ts"]!,true,true).importedFiles.map(row=>row.fileName).sort();
 expect(expected).toEqual(["./lazy.ts","./sub/b.ts"]);
 expect(second.manifest.sources.map(row=>row.path)).toContain("lazy.ts");
},60_000);

test("an edited file is derived again and a store that was torn or written by other code is ignored",async()=>{
 const w=workspace();
 await run(w.area,w.base,"a");
 writeFileSync(join(w.area,"sub/b.ts"),'import{c}from"./c.ts";export const b=c;');writeFileSync(join(w.area,"sub/c.ts"),"export const c=2;");
 resetNxAuthorizerSiteRowsV1();
 const edited=await run(w.area,w.base,"b"),oracle=await plain(w.area);
 expect(edited.digest).toBe(oracle.digest);expect(edited.manifest.sources.map(row=>row.path)).toContain("sub/c.ts");
 const store=join(dirname(nxAuthorizerMemoFileV1(w.base,w.area,"entry-b.ts",true)),"sites.json");
 expect(readFileSync(store,"utf8").length).toBeGreaterThan(10);
 for(const damage of["{\"version\":1,\"implementation\":\"other\",\"rows\":[]}","{torn","{\"version\":1,\"implementation\":null,\"rows\":42}"]){
  writeFileSync(store,damage);resetNxAuthorizerSiteRowsV1();
  const healed=await run(w.area,w.base,"c-"+damage.length);
  expect(healed.digest).toBe(oracle.digest);
 }
},60_000);
