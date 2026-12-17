import {resolve,dirname} from 'node:path';import {pathToFileURL} from 'node:url';
const {plannedEdits}=await import('./stage-cargo-path-diagnostic.mjs');const entries=new Map(plannedEdits.map(([p,,a])=>[resolve(p),a]));
Bun.plugin({name:'path-diagnostic-stage',setup(b){b.onResolve({filter:/^(?:\.{1,2}\/|\/)/},a=>{const p=resolve(dirname(a.importer||resolve('entry.ts')),a.path);if(entries.has(p))return{path:p}});b.onLoad({filter:new RegExp('^('+[...entries.keys()].map(RegExp.escape).join('|')+')$')},a=>({contents:a.path.endsWith('.json')?'export default '+entries.get(a.path):entries.get(a.path)!,loader:a.path.endsWith('.json')?'js':'ts'}))}});
await import(pathToFileURL(resolve(plannedEdits[2][0])).href);
