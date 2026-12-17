import {resolve,dirname} from 'node:path';import {pathToFileURL} from 'node:url';
const {plannedEdits}=await import('./stage-angle-grinder-live-archive-test.mjs'),[p,,after]=plannedEdits[0],file=resolve(p);
Bun.plugin({name:'grinder-live-archive-law',setup(builder){builder.onResolve({filter:/^(?:\.{1,2}\/|\/)/},args=>{const p=resolve(dirname(args.importer||resolve('entry.ts')),args.path);if(p===file)return{path:p}});builder.onLoad({filter:new RegExp('^'+RegExp.escape(file)+'$')},()=>({contents:after,loader:'ts'}))}});
await import(pathToFileURL(file).href);
