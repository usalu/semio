import {readFileSync} from "node:fs";
import {posix,win32} from "node:path";
import assert from "node:assert/strict";
const source=readFileSync(".cache/cg/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🟦️.ts","utf8"),schema=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json","utf8"));
const line=source.split("\n").find(line=>line.startsWith("export function rustImageReclaimDirectoryV1("));
assert.ok(line,"staged helper missing");
const declaration=line.replace("export function","function").replaceAll(":string","");
const create=new Function("dirname","join","basename","policy",declaration+";return rustImageReclaimDirectoryV1;");
const policy=schema.definitions.Policy.const.reclaim;
assert.equal(policy.claim,"rust-image-reclaim");assert.equal(policy.controlDirectory,".rust-reclaim");
const cases=[[posix,"/partition/m/u","/partition/.rust-reclaim/m"],[posix,"cache/m/u","cache/.rust-reclaim/m"],[win32,"C:\\cache\\r\\m\\u","C:\\cache\\r\\.rust-reclaim\\m"],[win32,"\\\\server\\share\\m\\u","\\\\server\\share\\.rust-reclaim\\m"]];
for(const [path,input,expected] of cases){const actual=create(path.dirname,path.join,path.basename,policy)(input);assert.equal(actual,expected,input);}
console.log(`staged path helper: ${cases.length} fixed POSIX/Windows vectors passed`);
