import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const patch=readFileSync(new URL("./warden-handover-schema.patch",import.meta.url),"utf8");
const lines=patch.split("\n");const start=lines.findIndex(x=>x.startsWith('+    "HandoverReady"'));const end=lines.findIndex((x,i)=>i>start&&x.startsWith('     "Lock"'));assert.ok(start>=0&&end>start);const fragment=lines.slice(start,end).filter(x=>x.startsWith("+")||x.startsWith(" ")).map(x=>x.slice(1)).join("\n");const definitions=JSON.parse('{'+fragment+'"end":{}}');const ajv=new Ajv({strict:false});
const ready=ajv.compile(definitions.HandoverReady),command=ajv.compile(definitions.HandoverCommand);const r={version:1,kind:"ready",nonce:"0".repeat(32),digest:"a".repeat(16),pid:123};const c={version:1,kind:"commit",nonce:r.nonce,digest:r.digest};assert.ok(ready(r));assert.ok(command(c));for(const bad of [{...r,pid:0},{...r,nonce:"bad"},{...r,extra:1},{...r,kind:"commit"}])assert.equal(ready(bad),false);for(const bad of [{...c,kind:"ready"},{...c,digest:"bad"},{...c,pid:1}])assert.equal(command(bad),false);console.log("Ajv staged handover schema: 2 valid and 7 invalid cases passed");
