/** 🦊 Runs the exact measurement cases on the installed Playwright Gecko runtime. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

const paths=["ifc-measure-keyboard-browser.test.ts","ifc-measurement-keys-browser.test.ts","ifc4-inch-measurement-browser.test.ts"];
for(const name of paths){
  const path=resolve(import.meta.dirname,name),source=readFileSync(path,"utf8");
  const prefix=source.indexOf("from"),marker=source.indexOf("chromium");
  assert.ok(prefix>=0&&marker>=0);
  assert.match(source,/import\s*\{\s*chromium\b/u);
  const gecko='import {launchGecko} from "./ifc-measure-gecko-launch.ts";\n'+source.replaceAll("chromium.launch()","launchGecko()");
  const quoted=Array.from(path,char=>".*+?^${}()|[]\\".includes(char)?"\\"+char:char).join("");
  Bun.plugin({name:"gecko-"+name,setup(builder){
    builder.onLoad({filter:new RegExp("^"+quoted+"$")},()=>({contents:gecko,loader:"ts",resolveDir:import.meta.dirname}));
  }});
}
