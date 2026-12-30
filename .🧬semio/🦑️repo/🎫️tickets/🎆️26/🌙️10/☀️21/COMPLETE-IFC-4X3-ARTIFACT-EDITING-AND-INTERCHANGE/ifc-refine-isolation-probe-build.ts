import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {app,pins,appSource} from './ifc-refine-isolation-overlay.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));
const probe=(s:string)=>appSource(s)+"\n;(window as any).__ifcIsolationProbe=()=>{const v=placedPreview(model),rows=(meshes:IfcTriangleMesh[]|undefined)=>meshes?.map(m=>[String(m.productId),String(m.entityId),m.indices.length]);return {camera:{...camera},center:v?.center,radius:v?.radius,savedCamera:model?.isolation?.camera,isolated:!!model?.isolation,meshes:rows(v?.meshes),placedMeshes:rows(model?.placed.meshes)};};\n";const transforms=new Map([[app,probe]]),sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');assert.equal(createHash('sha256').update(s).digest('hex'),hash);return[path,transforms.get(path)!(s)] as const;}));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'refine-isolation',setup(builder){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');builder.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}}]});
try{await import(pathToFileURL(join(dirname(app),'build.ts')).href);}finally{Bun.build=build;}
