import assert from 'node:assert/strict';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {file,update} from './ifc-indexed-straight-disk-overlay.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));const candidate=update(),buildFile=join(dirname(dirname(dirname(file))),'🧪️prototype','build.ts'),build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'indexed-disk-build',setup(builder){builder.onLoad({filter:/csg\.ts$/},args=>resolve(args.path)===file?{contents:candidate,loader:'ts',resolveDir:dirname(file)}:undefined)}}]});
try{await import(pathToFileURL(buildFile).href)}finally{Bun.build=build}
