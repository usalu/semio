/** 🏗️ Verify the public CLI generator admits the shared build door policy. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const root=process.cwd();
const fixture=JSON.parse(await readFile(new URL("./cli-build-policy.json",import.meta.url),"utf8"));
const source="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const {readRustSourceClosureV1}=await import(pathToFileURL(join(root,source)).href);
const closure=await readRustSourceClosureV1([fixture.entry],root,[],path=>readFile(path).catch(error=>{
 if(error.code==="ENOENT"||error.code==="ENOTDIR")return null;
 throw error;
}));
assert(closure.some(row=>row.path===fixture.policy),"CLI build script must admit the authored door policy");
console.log("CLI build-script Source includes the authored door policy");
