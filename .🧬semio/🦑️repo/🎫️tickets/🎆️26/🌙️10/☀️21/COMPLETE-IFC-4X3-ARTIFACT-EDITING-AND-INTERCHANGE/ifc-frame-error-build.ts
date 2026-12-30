import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {dirname,join,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {plugin} from 'bun';
import {updates,files} from './ifc-frame-error-overlay.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));const sources=updates();
(globalThis as any).__frameErrorHtml=sources.get(files.index);
const buildFile=join(dirname(files.app),'build.ts'),original=readFileSync(buildFile,'utf8'),anchor='readFile(join(root, "index.html"), "utf8")';assert.equal(original.split(anchor).length,2);
plugin({name:'frame-error-build-html',setup(builder){builder.onLoad({filter:/build\.ts$/},({path})=>path===buildFile?{contents:original.replace(anchor,'Promise.resolve((globalThis as any).__frameErrorHtml as string)'),loader:'ts',resolveDir:dirname(path)}:undefined)}});
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'frame-error-overlay',setup(builder){builder.onResolve({filter:/[.]ts$/},args=>{const target=resolve(args.resolveDir,args.path);return sources.has(target)?{path:target}:undefined});builder.onLoad({filter:/[.]ts$/},args=>{const contents=sources.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:'ts',resolveDir:dirname(args.path)}})}}]});
try{await import(pathToFileURL(buildFile).href)}finally{Bun.build=build;delete (globalThis as any).__frameErrorHtml}
