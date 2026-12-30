import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {geometry,polyline,app,pins,geometrySource,polylineSource,appSource} from './ifc-ellipse-recovery-overlay.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));
const transforms=new Map([[geometry,geometrySource],[polyline,polylineSource],[app,appSource]]),sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');assert.equal(createHash('sha256').update(s).digest('hex'),hash);return[path,transforms.get(path)!(s)] as const;}));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'ellipse-recovery',setup(builder){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');builder.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}}]});
try{await import(pathToFileURL(join(dirname(app),'build.ts')).href);}finally{Bun.build=build;}
