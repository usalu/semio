import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const source=await readFile(new URL("../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🛰️worker/🟨️.js",import.meta.url),"utf8");
const body=source.slice(source.indexOf("const matchingPage ="),source.indexOf("const navigate ="));
const match=new Function(body+";return matchingPage")();
const a="11111111-1111-4111-8111-111111111111",b="22222222-2222-4222-8222-222222222222";
const cases=JSON.parse(await readFile(new URL("./trial-pair-cases.json",import.meta.url),"utf8"));
for(const row of cases){const marker=id=>`<meta name="semio-trial-identity" content="${id}">`;const body=row.page==="none"?"":row.page==="comment"?`<!-- ${marker(a)} -->`:row.page==="release"?`<meta name="semio-page-identity" content="${"a".repeat(64)}">`:marker(row.page==="a"?a:b);assert.equal(await match(new Response(`<head>${body}</head>`),{trial:true,trialIdentity:row.listing==="a"?a:b}),row.expected,row.name)}
assert.equal(await match(new Response(`<head><meta name="semio-page-identity" content="${"a".repeat(64)}"></head>`),{pageIdentity:"a".repeat(64)}),true);
console.log("trial pair fixture passed");
