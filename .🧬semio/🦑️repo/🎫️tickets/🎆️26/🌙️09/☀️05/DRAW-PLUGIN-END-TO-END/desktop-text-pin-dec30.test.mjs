import {test} from 'node:test';
import assert from 'node:assert/strict';
import {once} from 'node:events';
import {spawn} from 'node:child_process';
import {createServer} from 'node:http';
import {mkdir,mkdtemp,readFile,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';

test('actual text launcher refuses preview and wrong version before Chromium',async()=>{
 const base=fileURLToPath(new URL('./🗑️generated/',import.meta.url));await mkdir(base,{recursive:true});const output=await mkdtemp(join(base,'text-pin-'));const version='a'.repeat(64);let kind='preview',requests=0;
 const server=createServer((request,response)=>{if(request.url!=='/semio-release.json')return response.writeHead(404).end();requests++;response.writeHead(200,{'content-type':'application/json'}).end(JSON.stringify({schema:'semio.release/v1',kind,version,entry:'assets/entry-A.js'}));});
 try{server.listen(0,'127.0.0.1');await once(server,'listening');const origin='http://127.0.0.1:'+server.address().port+'/';
  const run=async(label,pin)=>{const dir=join(output,label);const child=spawn('repo',['tools','exec','--light','node','--',fileURLToPath(new URL('./desktop-text-dec30.mjs',import.meta.url)),'--serve',origin,'--locale','en','--release-version',pin,'--output',dir],{stdio:'ignore'});assert.equal((await once(child,'exit'))[0],1);const report=JSON.parse(await readFile(join(dir,'journeys-report.json'),'utf8'));assert.deepEqual(report.journeys,[]);assert.equal(report.browserVersion,undefined);return report.failure;};
  assert.match(await run('preview',version),/production release/u);kind='release';assert.match(await run('wrong','b'.repeat(64)),/version changed/u);assert.equal(requests,2);
 }finally{server.close();await rm(output,{recursive:true,force:true});}
});
