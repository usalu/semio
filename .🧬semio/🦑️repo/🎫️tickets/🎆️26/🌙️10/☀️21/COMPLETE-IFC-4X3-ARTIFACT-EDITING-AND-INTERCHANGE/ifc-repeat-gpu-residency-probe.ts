/** 🖥️ Runs the signed GPU and software browser backends serially in one managed reservation. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
const test=resolve(import.meta.dirname,"ifc-mixed-editor-browser.test.ts"),outcomes=[];
for(const engine of ["chromium","webkit","webkit-software"]){
 const run=Bun.spawn(["repo","tools","exec","--light","bun","--","test",test],{
  env:{...process.env,IFC_SIGNED_GPU_TEST:engine==="webkit-software"?undefined:engine,IFC_CPU_REPEAT_TEST:engine==="webkit-software"?"1":undefined},stdin:"inherit",stdout:"inherit",stderr:"inherit",
 });
 outcomes.push({engine,exit:await run.exited});
}
console.log(JSON.stringify({outcomes}));
assert.ok(outcomes.every(row=>row.exit===0));
