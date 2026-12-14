import {test} from "bun:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {preparedRendererPublicationOptionsV1} from "../🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
for(const row of fixture.cases)test("prepared "+row.id+" carries actual output digests and held cut to commit",async()=>{
 const trace:string[]=[],files=Object.entries(row.files).map(([name,value])=>({name,sha256:hash(value as string)}));
 const options=preparedRendererPublicationOptionsV1({inventory:{files},recheck:async()=>{trace.push("package");}},()=>trace.push("cut"));
 assert.deepEqual(Object.fromEntries(options.expectedDigests),Object.fromEntries(Object.entries(row.files).map(([name,value])=>[name,hash(value as string)])));
 await options.beforeCommit();assert.deepEqual(trace,["cut","package","cut"]);
});

test("commit refuses stale cut or invalid package before publishing",async()=>{
 for(const fail of ["first cut","package","last cut"]){
  let checks=0,published=false;
  const options=preparedRendererPublicationOptionsV1({inventory:{files:[]},recheck:async()=>{if(fail==="package")throw Error(fail);}},()=>{checks++;if(fail==="first cut"&&checks===1||fail==="last cut"&&checks===2)throw Error(fail);});
  await assert.rejects(async()=>{await options.beforeCommit();published=true;},new RegExp(fail));assert.equal(published,false);
 }
});
