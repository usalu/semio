import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const {prefix}=await import("./check-tenoner-centered-editor.mjs"),first=new Map((await import("./compose-wood-tenoner-centered-full.mjs")).plannedEdits.map(([p,b])=>[p,b]));
for(const [p,a] of prefix)if(!first.has(p))first.set(p,await readFile(p,Buffer.isBuffer(a)?undefined:'utf8').catch(e=>{if(e.code==='ENOENT')return null;throw e;}));
globalThis.tenonerCenteredPrefix=prefix;
const {plannedEdits:core}=await import("./stage-process3d-replay-core-owner.mjs");
for(const [p,b,a] of core){if(prefix.has(p))assert.deepEqual(prefix.get(p),b,p);else first.set(p,b);prefix.set(p,a);}
for(const [p,b] of first){const live=await readFile(p,Buffer.isBuffer(b)?undefined:"utf8").catch(e=>{if(e.code==="ENOENT")return null;throw e;});assert.deepEqual(live,b,p+" changed");}
export const plannedEdits=Array.from(prefix,([p,a])=>[p,first.get(p),a]);
console.log("Full candidate and replay owner dry-composed "+plannedEdits.length+" guarded paths.");
