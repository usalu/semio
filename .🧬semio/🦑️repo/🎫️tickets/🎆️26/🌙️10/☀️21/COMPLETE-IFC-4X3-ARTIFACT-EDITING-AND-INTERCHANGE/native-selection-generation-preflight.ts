import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve,relative } from "node:path";
import pins from "./native-selection-generation-pins.json";
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),diff:typeof import("diff")=createRequire(import.meta.url)("diff");
const patch=await readFile(new URL("./native-selection-generation.patch",import.meta.url),"utf8");
assert.equal(sha(patch),"db4b284dd34ae1a652ac86376dc9aca1f20f68eab8326be4791b4c0d8753ec72");
const seen=new Set<string>();
for(const part of diff.parsePatch(patch)){
 assert.ok(part.oldFileName?.startsWith("a/"));const name=part.oldFileName.slice(2),file=resolve(name);
 assert.equal(part.newFileName,"b/"+name);assert.equal(relative(process.cwd(),file),name);assert.ok(!seen.has(name));seen.add(name);
 const source=await readFile(file,"utf8");assert.equal(sha(source),(pins as Record<string,string>)[name],name);
 const next=diff.applyPatch(source,part);assert.equal(typeof next,"string",name);console.log(JSON.stringify({file:name,from:sha(source),to:sha(next as string)}));
}
assert.equal(seen.size,4);assert.deepEqual([...seen].sort(),Object.keys(pins).sort());console.log("checked only; no source writes");
