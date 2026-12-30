import assert from 'node:assert/strict';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {file,update} from './ifc-road-seam-overlay.ts';
import {updates} from './ifc-standalone-r242-portable.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));const candidate=update(),buildFile=join(dirname(dirname(dirname(file))),'🧪️prototype','build.ts'),build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'road-seam-build',setup(builder){builder.onLoad({filter:/\.ts$/},args=>{const target=resolve(args.path),contents=target===file?candidate:updates.get(target);return contents===undefined?undefined:{contents,loader:'ts',resolveDir:dirname(target)}})}}]});
try{await import(pathToFileURL(buildFile).href)}finally{Bun.build=build}
