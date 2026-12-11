import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {publicationPath} from "./wgpu-publication-location.mjs";
const cases=JSON.parse(readFileSync(new URL("./wgpu-publication-location-cases.json",import.meta.url),"utf8"));
for(const c of cases){const value=c.value==="prepared"?resolve("cut","prototype","wasm"):c.value==="relative"?join("cut","prototype","wasm"):"";if(c.accepted)assert.equal(publicationPath(value),value);else assert.throws(()=>publicationPath(value),/absolute/)}
console.log("publication location: "+cases.length+" cases passed");
