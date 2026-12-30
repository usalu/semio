import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { readFileSync } from 'node:fs';
import { compareOwnerSnapshots } from './pdf-owner-graph-compare.mjs';

const {base,vectors}=JSON.parse(readFileSync(new URL('./pdf-owner-graph-compare-vectors.json',import.meta.url),'utf8'));
const changed = fn => {const x=structuredClone(base);fn(x);return x};
test('ordered owner, runtime route, declared build paths and features match independent Python',()=>{
 const py=spawnSync(process.env.PDF_ACCEPTANCE_PYTHON??'python3',[fileURLToPath(new URL('./pdf-owner-graph-compare-oracle.py',import.meta.url))],{input:JSON.stringify(vectors),encoding:'utf8'});assert.equal(py.status,0,py.stderr);const expected=JSON.parse(py.stdout);assert.deepEqual(expected,vectors.map(v=>v.expected));assert.deepEqual(vectors.map(v=>compareOwnerSnapshots(v.before,v.after).length===0),expected);
});
test('malformed snapshots fail closed',()=>{for(const bad of [{},changed(x=>x.build.owners=[]),changed(x=>x.graph.playground.app='other'),changed(x=>delete x.build.features)])assert.throws(()=>compareOwnerSnapshots(base,bad),/invalid or incomplete/)});
