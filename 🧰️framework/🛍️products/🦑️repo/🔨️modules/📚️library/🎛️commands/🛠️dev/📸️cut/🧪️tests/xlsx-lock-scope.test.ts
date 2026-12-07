import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {relative,sep} from "node:path";
import {scopedSnapshotLockRootsV1,snapshotLockRootsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
import fixture from "./xlsx-lock-scope.json" with {type:"json"};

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
