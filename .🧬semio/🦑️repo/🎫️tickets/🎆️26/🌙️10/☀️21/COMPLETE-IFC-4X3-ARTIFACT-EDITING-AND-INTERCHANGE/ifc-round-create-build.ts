import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {plugin} from 'bun';
import {author,schema,app,index,pins,authorSource,schemaSource,appSource,indexSource} from './ifc-round-create-overlay.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));
const transforms=new Map([[author,authorSource],[schema,schemaSource],[app,appSource],[index,indexSource]]),sources=new Map([...pins].map(([path,hash])=>{const s=readFileSync(path,'utf8');assert.equal(createHash('sha256').update(s).digest('hex'),hash);return[path,transforms.get(path)!(s)] as const;}));
(globalThis as any).__roundRadiusHtml=sources.get(index);
const buildFile=join(dirname(app),'build.ts'),original=readFileSync(buildFile,'utf8'),anchor='readFile(join(root, "index.html"), "utf8")';
assert.equal(original.split(anchor).length,2);
const virtualBuild=original.replace(anchor,'Promise.resolve((globalThis as any).__roundRadiusHtml as string)');
plugin({name:'round-create-html',setup(builder){builder.onLoad({filter:/build\.ts$/},({path})=>path===buildFile?{contents:virtualBuild,loader:'ts',resolveDir:dirname(path)}:undefined);}});
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'round-create',setup(builder){for(const [path,contents] of sources){if(path===index||path===schema)continue;const filter=new RegExp('^'+path.replace(/[.*+?^\x24{}()|[\]\\]/g,'\\$&')+'$');builder.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}}]});
try{await import(pathToFileURL(buildFile).href);}finally{Bun.build=build;delete (globalThis as any).__roundRadiusHtml;}
