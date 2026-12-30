import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import assert from "node:assert/strict";
const root=process.cwd();
const land="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🩺️live-gaps/";
const language="🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
const source=readFileSync(resolve(root,land,"🟦️.ts"),"utf8");
const old='notice(say(language,gaps.length?"gaps":"passed",{check:name,count:gaps.length,seconds:seconds()}));';
assert.equal(source.split(old).length-1,1,"guard: live caller changed; re-evaluate proposal");
const {bindCatalogV1,textV1}=await import(pathToFileURL(resolve(root,language)).href);
const texts=JSON.parse(readFileSync(resolve(root,land,"📖️texts/🔣️.json"),"utf8"));
const fixtures=JSON.parse(readFileSync(new URL("./locale-vectors.json",import.meta.url),"utf8"));
const catalog=bindCatalogV1("land-live-gaps",texts).catalog;
for(const c of fixtures.cases){
 const key=c.count?"gaps":"passed";
 const oldValues={check:c.check,count:c.count,seconds:c.seconds};
 if(c.count===0) assert.throws(()=>textV1(catalog,key,c.language,oldValues),/unknown-placeholder:passed:count/);
 const values=c.count?oldValues:{check:c.check,seconds:c.seconds};
 const result=textV1(catalog,key,c.language,values);
 const oracle=texts.messages[key][c.language].replace(/\{(\w+)\}/g,(_,name)=>String(values[name]));
 assert.equal(result,c.expected,c.id);
 assert.equal(oracle,c.expected,c.id+" independent interpolation");
}
console.log("4 bilingual vectors passed; old zero-gap call refused in both languages");
