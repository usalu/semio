import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {path,pre,sectorSource} from './ifc-ellipse-sector-overlay.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));
const input=readFileSync(path,'utf8');assert.equal(createHash('sha256').update(input).digest('hex'),pre);const contents=sectorSource(input);
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'ellipse-sector',setup(builder){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');builder.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}]});
try{await import(pathToFileURL(join(dirname(path),'../../🧪️prototype/build.ts')).href);}finally{Bun.build=build;}
