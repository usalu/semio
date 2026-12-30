import assert from 'node:assert/strict';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {updates,files} from './ifc-earlier-unit-overlay.ts';
const sources=updates(),output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'earlier-unit',setup(builder){builder.onResolve({filter:/[.]ts$/},args=>{const target=resolve(args.resolveDir,args.path);return sources.has(target)?{path:target}:undefined});builder.onLoad({filter:/[.]ts$/},args=>{const contents=sources.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:'ts',resolveDir:dirname(args.path)}})}}]});
try{await import(pathToFileURL(join(dirname(files.panel),'build.ts')).href)}finally{Bun.build=build}
