import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import pins from "./ifc-earlier-measurement-pins.json";
const diff:typeof import("diff")=createRequire(import.meta.url)("diff");
const patch=readFileSync(new URL("./ifc-earlier-measurement.patch",import.meta.url),"utf8"),updates=new Map<string,string>();
for(const part of diff.parsePatch(patch)){
 const relative=part.oldFileName!.slice(2),path=resolve(relative),before=readFileSync(path,"utf8");
 assert.equal(part.newFileName,"b/"+relative);assert.equal(createHash("sha256").update(before).digest("hex"),(pins as Record<string,string>)[relative]);
 const after=diff.applyPatch(before,part);assert.equal(typeof after,"string");updates.set(path,after as string);
}
assert.equal(updates.size,Object.keys(pins).length);
const escaped=[...updates.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&"));
Bun.plugin({name:"earlier-measurement-shadow",setup(builder){builder.onLoad({filter:new RegExp("^(?:"+escaped.join("|")+")$")},args=>{const contents=updates.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts"};});}});
export {updates};
