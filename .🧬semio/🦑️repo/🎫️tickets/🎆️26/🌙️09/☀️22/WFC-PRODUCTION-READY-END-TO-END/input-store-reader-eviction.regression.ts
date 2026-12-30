import assert from 'node:assert/strict';
import {mkdtemp,readFile,readdir,rm,utimes,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import {inputKeyV1,keepInputProductV1,lookupInputProductV1,type InputManifestV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/♻️input-store/🟦️.ts';

const base=join(import.meta.dir,'🗑️generated'),area=await mkdtemp(join(base,'lease-'));
try{
 const store=join(area,'s'),file=join(area,'f');await writeFile(file,'retained bytes');
 const manifest=(value:string):InputManifestV1=>({version:1,product:{kind:'wasm-web',owner:'fixture',mode:'prototype',name:'fixture'},files:[{path:'source.rs',sha256:'0'.repeat(64)}],facts:[{name:'version',value}]});
 const first=manifest('0'),files=new Map([['f',file]]);
 await keepInputProductV1(store,first,files,{});
 const held=await lookupInputProductV1(store,first);assert.ok(held.hit);
 const path=held.files.get('f');assert.ok(path);assert.equal(await readFile(path,'utf8'),'retained bytes');
 const key=inputKeyV1(first),folder=join(store,(await readdir(store)).find(name=>name.endsWith(key))!),old=new Date(1000);
 await utimes(folder,old,old);
 for(const version of ['1','2','3'])await keepInputProductV1(store,manifest(version),files,{});
 assert.equal(await readFile(path,'utf8'),'retained bytes','a reader must retain access through its copy');
}finally{await rm(area,{recursive:true,force:true});}
