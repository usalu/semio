import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {relative,sep} from "node:path";
import {scopedSnapshotLockRootsV1,snapshotLockRootsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import {textV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../../🌱️birth/📨️playground-request/🟦️.ts";
import {DEV_TEXTS_V1} from "../../📖️texts/🟦️.ts";
import fixture from "./xlsx-lock-scope.json" with {type:"json"};
import fallbackTexts from "./xlsx-lock-fallback-texts.json" with {type:"json"};
import integrated from "./xlsx-integrated-lock-scope.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
const reasonSchema=schema.$defs.XlsxLockFallbackReason;

test("the lock settlement fallback renders in both declared languages",()=>{
 const db=new Database(":memory:");
 try{
  const replaceReason=db.query("SELECT replace(?1, '{reason}', ?2) AS message");
  for(const [language,template] of Object.entries(fallbackTexts.templates)){
   const expected=replaceReason.get(template,fallbackTexts.reason) as {message:string};
   expect(textV1(DEV_TEXTS_V1.catalog,"cut.xlsx-lock-fallback",language,{reason:fallbackTexts.reason})).toBe(expected.message);
  }
 }finally{db.close();}
});

test("the actual playground request selects its XLSX lock settlement mode",async()=>{
 const {xlsxSnapshotLockModeV1}=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["xlsxSnapshotLockModeV1"]);
 const db=new Database(":memory:");
 try{
  const oracle=db.query("select case when ?2 <> 'react' or ?3 <> 'prototype' then null when ?1 = 's' and ?4 = '--source-cut=xlsx' then 'integrated' when ?1 = 'stdio-xlsx' and ?4 = '--source-cut' then 'standalone' end as mode");
  for(const row of integrated.routes){
   const request=rootDevPlaygroundRequestV1(["dev","playground",row.variant,row.renderer,row.profile,row.flag]);
   const result=xlsxSnapshotLockModeV1(request)??null;
   expect(oracle.get(row.variant,row.renderer,row.profile,row.flag)).toEqual({mode:row.mode});
   expect(result).toBe(row.mode);
  }
 }finally{db.close();}
});

test("XLSX settlement admits only proven component and emitter workspaces",async()=>{
 const source=readFileSync(new URL("../🔒️xlsx-lock-scope.ts",import.meta.url),"utf8"),start=source.indexOf("export function xlsxSnapshotLockSettlerV1"),code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start).replace("export function","function"));
 const db=new Database(":memory:"),signal=new AbortController().signal;
 try { for(const row of [...fixture.cases,{...fixture.cases[0],id:"pinned"}]){
  const seen:string[][]=[];
  const select=new Function("componentSnapshotPlanV1","DESCRIPTOR_EMITTER_MANIFEST_V1","cargoWorkspaceForManifest","scopedSnapshotLockSettlerV1","settleSnapshotCargoLocksV1","relative","sep",code+";return xlsxSnapshotLockSettlerV1;")(
   (_workspace:string,_stage:string)=>{if(row.plan==="unavailable")throw Error("missing plan");return {passes:[{manifest:row.plan==="changed"&&_stage==="/stage"?"/live/new-office/Cargo.toml":"/live/office/Cargo.toml"},{manifest:"/live/stdio/Cargo.toml"}],jobs:row.plan==="jobs"?[{}]:[]};},
   "emitter/Cargo.toml",(_stage:string,manifest:string)=>({manifest:row.plan==="missing"&&manifest==="emitter/Cargo.toml"?undefined:fixture.owners[manifest as keyof typeof fixture.owners]}),
   (scope:any)=>async(input:any)=>{seen.push(scope.manifests);return scopedSnapshotLockRootsV1({...input,...scope});},
   async(input:any)=>snapshotLockRootsV1(input.files),relative,sep);
  const roots=await select("/live",new Set(row.selection),row.id==="pinned")({stage:"/stage",files:fixture.files,signal});
  expect(roots).toEqual(row.roots);
  if(row.id==="selected"){expect(new Set(seen[0])).toEqual(new Set(["office/Cargo.toml","stdio/Cargo.toml","emitter/Cargo.toml"]));expect((db.query("select count(*) n from json_each(?1) where value='unrelated'").get(JSON.stringify(roots)) as {n:number}).n).toBe(0);}
  if(row.id==="pinned")expect(new Set(seen[0])).toEqual(new Set(["office/Cargo.toml","stdio/Cargo.toml"]));
 } } finally {db.close();}
});

test("integrated XLSX settles renderer owners only for matching complete cuts",async()=>{
 const source=readFileSync(new URL("../🔒️xlsx-lock-scope.ts",import.meta.url),"utf8"),code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(source.indexOf("export function xlsxSnapshotLockSettlerV1")).replace("export function","function")),db=new Database(":memory:");
 try{for(const row of integrated.cases){
  let manifests:string[]=[],reasons:string[]=[];
  const select=new Function("componentSnapshotPlanV1","DESCRIPTOR_EMITTER_MANIFEST_V1","cargoWorkspaceForManifest","scopedSnapshotLockSettlerV1","settleSnapshotCargoLocksV1","preparedRendererCargoSelectionsV1","preparedRendererRequestV1","relative","sep",code+";return xlsxSnapshotLockSettlerV1;")(
   (_workspace:string,stage:string,ids:Set<string>)=>({passes:row.mode==="missing-plugin"&&ids.size===1&&ids.has("space")?[]:[{manifest:"/live/hub/Cargo.toml",packages:[...ids].map(id=>({name:row.mode==="component"&&stage==="/stage"?id+"-changed":id,manifest:`/live/hub/${id}/Cargo.toml`}))}],jobs:row.mode==="jobs"?[{}]:[],stageAfter:row.mode==="stage-after"?{one:["job"]}:{}}),
   "emitter/Cargo.toml",(root:string,manifest:string)=>({manifest:row.mode==="owner"&&root==="/stage"?"changed/Cargo.toml":manifest.startsWith("renderer/")?"framework/Cargo.toml":"Cargo.toml"}),
   (scope:any)=>async()=>{manifests=scope.manifests;return ["scoped"];},async()=>["full"],
   (root:string)=>[{manifest:row.mode==="renderer"&&root==="/stage"?"other/Cargo.toml":"renderer/Cargo.toml",packages:["renderer"]}],()=>true,relative,sep);
  const settle=select("/live",new Set(["space","stdio","stdio-office"]),row.pinned,true,(reason:string)=>reasons.push(reason)),input={stage:"/stage",files:[],signal:new AbortController().signal},result=await settle(input);
  if(row.mode==="jobs")expect(await settle(input)).toEqual(["full"]);
  const oracle=(db.query("select ? not in ('component','renderer','owner','jobs','stage-after','missing-plugin') ok").get(row.mode) as {ok:number}).ok;
  expect(result).toEqual([row.scoped?"scoped":"full"]);expect(Boolean(oracle)).toBe(row.scoped);
  const reason=(db.query("select case ? when 'component' then 'plan-mismatch' when 'renderer' then 'renderer-mismatch' when 'owner' then 'owner-mismatch' when 'jobs' then 'plan' when 'stage-after' then 'plan' when 'missing-plugin' then 'component-plan' end reason").get(row.mode)as{reason:string|null}).reason;
  expect(reasons).toEqual(reason?[reason]:[]);for(const value of reasons)expect(reasonSchema.enum).toContain(value);
  if(row.scoped){expect(manifests).toContain("renderer/Cargo.toml");expect(manifests.includes("emitter/Cargo.toml")).toBe(!row.pinned);}
 }}finally{db.close();}
});

test("scoped lock proof reports one bounded fallback and retains every root",async()=>{
 const signal=new AbortController().signal,files=["Cargo.toml","Cargo.lock","other/Cargo.toml","other/Cargo.lock"],all=snapshotLockRootsV1(files);
 for(const row of [{manifests:[],owner:"Cargo.toml",reason:"empty-manifests"},{manifests:["absent/Cargo.toml"],owner:"Cargo.toml",reason:"missing-manifest"},{manifests:["Cargo.toml"],owner:undefined,reason:"missing-owner"},{manifests:["Cargo.toml"],owner:"other/Cargo.toml",reason:"missing-owner-lock",files:["Cargo.toml","Cargo.lock","other/Cargo.toml"]},{manifests:["Cargo.toml"],owner:"throw",reason:"owner-error"}]){
  const reasons:string[]=[],actualFiles=row.files??files,roots=await scopedSnapshotLockRootsV1({stage:"/stage",files:actualFiles,signal,manifests:row.manifests,workspaceManifest:()=>{if(row.owner==="throw")throw Error("unbounded private path");return row.owner;},onFallback:reason=>reasons.push(reason)});
  expect(roots).toEqual(snapshotLockRootsV1(actualFiles));expect(reasons).toEqual([row.reason]);expect(reasonSchema.enum).toContain(row.reason);
 }
 expect(all.length).toBe(2);
});
