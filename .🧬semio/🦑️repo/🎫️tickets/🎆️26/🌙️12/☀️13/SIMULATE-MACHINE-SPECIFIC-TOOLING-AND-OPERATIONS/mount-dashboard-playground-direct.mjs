import assert from "node:assert/strict";import {readFile,writeFile} from "node:fs/promises";import {resolve} from "node:path";
const {plannedEdits}=await import('./compose-dashboard-playground-direct.mjs');
for(const[p,b]of plannedEdits){assert(Buffer.byteLength(resolve(p))<=256,p);assert.deepEqual(await readFile(p,'utf8'),b,p)}
for(const[p,b,a]of plannedEdits){assert.deepEqual(await readFile(p,'utf8'),b,p);await writeFile(p,a);assert.deepEqual(await readFile(p,'utf8'),a,p)}
console.log('Mounted '+plannedEdits.length+' guarded dashboard playground paths.');
