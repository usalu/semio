import {resolve,dirname,join} from 'node:path';import {mkdirSync} from 'node:fs';
process.env.SEMIO_TEST_ARTIFACT_DIR=join(import.meta.dir,'🗑️generated');mkdirSync(process.env.SEMIO_TEST_ARTIFACT_DIR,{recursive:true});import {pathToFileURL} from 'node:url';
const {plannedEdits}=await import('./stage-snapshot-namespace-gc.mjs'),entries=new Map(plannedEdits.map(([p,,a])=>[resolve(p),a]));
if(process.env.REPRO_ORIGINAL_GC==='1')entries.delete(resolve(plannedEdits[0][0]));
Bun.plugin({name:'snapshot-gc-stage',setup(b){b.onResolve({filter:/^(?:\.{1,2}\/|\/)/},a=>{const p=resolve(dirname(a.importer||resolve('entry.ts')),a.path);if(entries.has(p))return{path:p}});b.onLoad({filter:new RegExp('^('+[...entries.keys()].map(RegExp.escape).join('|')+')$')},a=>({contents:a.path.endsWith('.json')?'export default '+entries.get(a.path):entries.get(a.path)!,loader:a.path.endsWith('.json')?'js':'ts'}))}});
await import(pathToFileURL(resolve(plannedEdits[1][0])).href);
