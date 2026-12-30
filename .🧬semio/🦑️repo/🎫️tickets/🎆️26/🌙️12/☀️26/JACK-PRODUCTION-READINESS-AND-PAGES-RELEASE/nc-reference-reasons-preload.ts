import "./nc-reference-preload.ts";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {plugin} from "bun";

const target=join(import.meta.dirname,"🗑️generated/nc/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️reference/🟦️.integration.test.ts");
plugin({name:"Reference exact refusal assertions",setup(builder){
 builder.onLoad({filter:/🟦️\.integration\.test\.ts$/u},({path})=>{
  if(path!==target)return;
  const bytes=readFileSync(path);assert.equal(createHash("sha256").update(bytes).digest("hex"),"353f55b10362555aba71ec731443693a6faf4282e217b630652d93fa1b01862a");
  const needle='await expect(invoke()).rejects.toThrow();',source=bytes.toString("utf8");assert.equal(source.split(needle).length,3);
  const first=source.replace(needle,'const coreFailure=await invoke().then(()=>undefined,error=>error);expect(failure(coreFailure)).toContain("Site core differs from inventory");');
  return {contents:first.replace(needle,'const headFailure=await invoke().then(()=>undefined,error=>error);expect(failure(headFailure)).toContain("Model and browser publication receipts differ");'),loader:"ts"};
 });
}});
