import assert from 'node:assert/strict';
import {resolve,dirname,join,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {overlayPlugin,panel} from './ifc-earlier-logical-overlay.ts';
assert.ok(process.argv[2]&&resolve(process.argv[2]).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),overlayPlugin()]});
try{await import(pathToFileURL(join(dirname(panel),'build.ts')).href);}finally{Bun.build=build;}
