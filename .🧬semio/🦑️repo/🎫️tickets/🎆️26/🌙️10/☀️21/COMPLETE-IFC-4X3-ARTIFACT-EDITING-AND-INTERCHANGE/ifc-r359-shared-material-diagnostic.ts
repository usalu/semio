/** 🔍 Captures the actual shared-material refusal context without changing the registered case. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const file=resolve(import.meta.dirname,"ifc2x3-direct-material-browser.test.ts"),source=readFileSync(file,"utf8");
const anchor='await page.waitForFunction(()=>document.querySelector("#material-status")?.textContent?.includes("shared or unavailable"));';
assert.equal(source.split(anchor).length,2);
const probe=anchor.slice(0,-1)+`.catch(async error=>{
  const details=await page.evaluate(()=>Object.fromEntries(["status","material-status","material-view","inspect-materials","entity","create-material-assignment"].map(id=>{
    const node=document.getElementById(id);
    return [id,{text:node?.textContent?.slice(0,200),value:node?.value,hidden:node?.hidden,disabled:node?.disabled}];
  })));
  console.log(JSON.stringify({details}));
  throw error;
});`;
const patched=source.replace(anchor,()=>probe);
Bun.plugin({name:"shared-material-diagnostics",setup(builder){
  builder.onLoad({filter:/ifc2x3-direct-material-browser\.test\.ts$/u},args=>{
    if(args.path===file)return {contents:patched,loader:"ts",resolveDir:import.meta.dirname};
  });
}});
