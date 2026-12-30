import {createRequire} from 'node:module';
import {readFile} from 'node:fs/promises';
import {resolve,extname,parse} from 'node:path';
const cwd=process.cwd();
const require=createRequire(resolve('app.ts'));
const {build}=require('esbuild');
const result=await build({
 absWorkingDir:parse(cwd).root,
 entryPoints:['app.ts','worker.ts','style.css'],
 bundle:true,format:'esm',write:false,outdir:'out',minify:true,target:'es2022',
 plugins:[{name:'imports',setup(build){
 build.onResolve({filter:/.*/},({path,importer})=>({path:importer?createRequire(importer).resolve(path):resolve(cwd,path),namespace:'source'}));
 build.onLoad({filter:/.*/,namespace:'source'},async ({path})=>({contents:await readFile(path),loader:extname(path).slice(1)}));
 }}]
});
console.log(result.outputFiles.map(f=>[f.path,f.contents.length]));
