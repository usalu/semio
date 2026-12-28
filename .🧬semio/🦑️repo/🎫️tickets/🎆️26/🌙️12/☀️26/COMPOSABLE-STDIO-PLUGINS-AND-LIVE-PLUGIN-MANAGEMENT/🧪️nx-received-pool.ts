import {requireReceivedNxPoolV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/📥️inputs/🔐️received-pool.ts";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🏠️received-root/🔣️pool.json" with {type:"json"};
import schema from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🏠️received-root/🔣️pool.schema.json" with {type:"json"};
import Ajv from "ajv";
import ts from "typescript";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
assert(new Ajv({strict:true}).validate(schema,fixture));
const expected="/exact/pool/m",dir="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🏠️received-root",missing=join(dir,".absent-"+crypto.randomUUID());
for(const row of fixture.cases){let ok=true;try{requireReceivedNxPoolV1(row.kind==="directory"?dir:row.kind==="file"?import.meta.path:missing,expected,row.bound?expected:expected+"-other")}catch{ok=false}assert.equal(ok,row.accepted,row.id)}
const s=readFileSync("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts","utf8"),i=s.indexOf("export async function withOriginalNxGraphNativeStorageV1"),r=s.slice(i,s.indexOf("\n}",i));
assert.equal(ts.createSourceFile("graph.ts",s,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS).parseDiagnostics.length,0);
assert(r.indexOf("nxGraphReceivedStoreRootV1")<r.indexOf("requireReceivedNxPoolV1"));assert(r.indexOf("requireReceivedNxPoolV1")<r.indexOf("withRepositoryNxGraphNativeStorageV1"));
console.log("PASS four received-pool cases (actual filesystem guard, Ajv) and ordering at real graph entry");
