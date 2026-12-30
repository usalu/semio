import {test} from 'node:test';
import assert from 'node:assert/strict';
import {once} from 'node:events';
import {spawn} from 'node:child_process';
import {createServer} from 'node:http';
import {mkdir,mkdtemp,readFile,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';

test('text-path export CLI refuses preview and wrong version before browser launch',async()=>{
 const base=fileURLToPath(new URL('./🗑️generated/',import.meta.url));await mkdir(base,{recursive:true});const output=await mkdtemp(join(base,'stp-')),version='a'.repeat(64);let kind='preview',requests=0;
 const server=createServer((request,response)=>{if(request.url!=='/semio-release.json')return response.writeHead(404).end();requests++;response.writeHead(200,{'content-type':'application/json'}).end(JSON.stringify({schema:'semio.release/v1',kind,version,entry:'assets/entry.js'}));});
 try{server.listen(0,'127.0.0.1');await once(server,'listening');const origin='http://127.0.0.1:'+server.address().port+'/';
  const run=async(name,pin)=>{const dir=join(output,name),child=spawn('repo',['tools','exec','--light','node','--',fileURLToPath(new URL('./pages-svg-textpath-dec30.mjs',import.meta.url)),'--serve',origin,'--locale','en','--release-version',pin,'--output',dir],{stdio:'ignore'});assert.equal((await once(child,'close'))[0],1);const report=JSON.parse(await readFile(join(dir,'svg-textpath.json'),'utf8'));assert.equal(report.failure.phase,'preflight');assert.equal(report.browserVersion,undefined);return report.failure.message;};
  assert.match(await run('preview',version),/production release/);kind='release';assert.match(await run('wrong','b'.repeat(64)),/version changed/);assert.equal(requests,2);
 }finally{server.close();await rm(output,{recursive:true,force:true});}
});
