import {test} from "bun:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import {ensurePlaygroundEngineV1,exactPlaygroundSurfaceV1} from "../🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
const root=resolve("owned");
const delivery={id:"surface",root,entry:join(root,"framework_surface.js"),packageName:"surface",files:["framework_surface_bg.wasm","framework_surface.js","framework_surface.d.ts","framework_surface_bg.wasm.d.ts"]};
const actual={path:delivery.root,packageName:delivery.packageName,declaredFiles:delivery.files,files:[...delivery.files,"package.json",".gitignore"]};

test("surface inventory agrees with independent Node set comparison",()=>{
 const oracle=(value:typeof actual)=>value.path===delivery.root&&value.packageName===delivery.packageName&&new Set(value.declaredFiles).size===4&&value.declaredFiles.every(x=>delivery.files.includes(x))&&new Set(value.files).size===6&&value.files.every(x=>[...delivery.files,"package.json",".gitignore"].includes(x));
 const cases=[actual,{...actual,path:"/foreign"},{...actual,packageName:"wrong"},{...actual,declaredFiles:delivery.files.slice(1)},{...actual,files:[...actual.files,"extra"]},{...actual,files:[...actual.files.slice(0,-1),actual.files[0]!]}];
 for(const value of cases)assert.equal(exactPlaygroundSurfaceV1(delivery,value),oracle(value));
 assert.equal(exactPlaygroundSurfaceV1({...delivery,files:delivery.files.slice(1)},actual),false);
});

for(const row of fixture.cases)test("engine path "+JSON.stringify(row),async()=>{
 const db=new Database(":memory:");try {
  const oracle=db.query<{trace:string;accept:number},{$id:string;$defer:number;$missing:number;$valid:number;$stale:number}>(`select case
    when $id = 'puzzle' and $defer then json_array()
    when $id = 'surface' and $missing then json_array('missing','produce','verify')
    when $id = 'surface' and $valid and $stale > 0 then json_array('missing','verify','produce','verify')
    when $id = 'surface' then json_array('missing','verify')
    when $missing then json_array('missing','produce')
    else json_array('missing') end as trace,
    ($id <> 'surface' or ($valid and $stale <= (1 - $missing))) as accept`);
  const result=oracle.get({$id:row.id,$defer:Number(row.deferPuzzle),$missing:Number(row.missing),$valid:Number(row.valid),$stale:row.staleChecks})!;
  assert.deepEqual(JSON.parse(String(result.trace)),row.trace);
  assert.equal(Boolean(result.accept),row.accept);
 } finally {db.close();}
 const trace:string[]=[];
 let remaining=row.staleChecks;
 const run=ensurePlaygroundEngineV1(row.id,row.deferPuzzle,()=>{trace.push("missing");return row.missing;},async()=>{trace.push("produce");},async()=>{trace.push("verify");if(!row.valid)throw Error("invalid surface");return remaining--<=0;});
 if(row.valid)assert.equal(await run,row.accept);else await assert.rejects(run,/invalid surface/);
 assert.deepEqual(trace,row.trace);
});
