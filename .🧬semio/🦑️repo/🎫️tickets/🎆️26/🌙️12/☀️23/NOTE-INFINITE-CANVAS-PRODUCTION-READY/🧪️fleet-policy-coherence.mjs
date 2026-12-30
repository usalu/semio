import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import Ajv from 'ajv';
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url)), fixture=JSON.parse(await readFile(path.join(ticket,'🧫️fleet-policy-coherence.json'),'utf8'));
const fleet=path.join(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready'),ready=path.join(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready');
const blocker=JSON.parse(await readFile(path.join(fleet,'🔣️.json'),'utf8')),worker=JSON.parse(await readFile(path.join(ready,'🧬️schema/🔣️.json'),'utf8'));
const validate=new Ajv().compile({type:'integer',minimum:1,maximum:Number.MAX_SAFE_INTEGER});for(const row of fixture.roster)assert.equal(validate(row.value),row.valid,row.name);
assert(validate(blocker.policy.roster.deadlineMilliseconds));for(const code of ['policy-roster-missing','policy-roster-invalid'])for(const lang of ['en','de'])assert(blocker.errors[code][lang]);
const limits=worker.definitions.WorkerReadPolicy.const;for(const key of fixture.workerLimits)assert(validate(limits[key]),key);
const files=['📐️observation/🦀️.rs','🩺️workers/🦀️.rs','🩺️workers/🪪️enrichment/🦀️.rs'];const found=new Set();for(const name of files){const s=await readFile(path.join(ready,name),'utf8');for(const m of s.matchAll(/(?:observation::)?limit\("([^"]+)"\)/g))found.add(m[1])}assert.deepEqual([...found].sort(),[...fixture.workerLimits].sort());
const cases=JSON.parse(await readFile(path.join(ready,'🩺️workers/🧪️tests/worker-read-policy.json'),'utf8'));
const policySchema={type:'object',required:fixture.workerLimits,properties:Object.fromEntries(fixture.workerLimits.map(key=>[key,{type:'integer',minimum:1,maximum:Number.MAX_SAFE_INTEGER}]))};const checkPolicy=new Ajv().compile(policySchema);
for(const row of cases.cases){const value=structuredClone(cases.valid);if(row.key){if(row.change==='remove')delete value[row.key];else value[row.key]=row.value}assert.equal(checkPolicy(value),row.valid,row.name)}
assert(checkPolicy(limits));
console.log(JSON.stringify({workerCases:cases.cases.length,rosterCases:fixture.roster.length,workerLimits:[...found].sort(),deadline:blocker.policy.roster.deadlineMilliseconds,localizedErrors:2}));
