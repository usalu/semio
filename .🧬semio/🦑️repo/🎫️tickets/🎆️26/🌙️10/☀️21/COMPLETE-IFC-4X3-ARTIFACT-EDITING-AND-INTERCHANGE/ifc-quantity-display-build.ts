import assert from 'node:assert/strict';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {updates,panel} from './ifc-quantity-display-overlay.ts';
const sources=updates(),output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'quantity-display',setup(builder){builder.onResolve({filter:/[.]ts$/},args=>{const target=resolve(args.resolveDir,args.path);return sources.has(target)?{path:target}:undefined});builder.onLoad({filter:/[.]ts$/},args=>{const contents=sources.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:'ts',resolveDir:dirname(args.path)}})}}]});
try{await import(pathToFileURL(join(dirname(panel),'build.ts')).href)}finally{Bun.build=build}
