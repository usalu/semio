/** 🧭 Compares stock Firefox BiDi activation of native and IFC controls. */
import assert from 'node:assert/strict';
import {createServer} from 'node:http';
import {spawn} from 'node:child_process';
import {createRequire} from 'node:module';
import {mkdtemp,mkdir,readFile,rm} from 'node:fs/promises';
import {join,resolve,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
const root=dirname(fileURLToPath(import.meta.url)),site=join(root,'🗑️generated/r238-auth'),profileRoot=await mkdtemp(join(root,'🗑️generated/ff-activation-')),profile=join(profileRoot,'p');await mkdir(profile);
const server=createServer(async(req,res)=>{const path=new URL(req.url,'http://localhost').pathname;if(path==='/native'){res.setHeader('content-type','text/html');res.end('<button id="native" type="button">Native</button>');return;}try{const name=path==='/'?'index.html':path.slice(1);if(!/^[A-Za-z0-9_.-]+$/.test(name))throw Error();const data=await readFile(join(site,name));res.setHeader('content-type',name.endsWith('.js')?'text/javascript':'text/html; charset=utf-8');res.end(data)}catch{res.writeHead(404);res.end()}});
const pause=ms=>new Promise(r=>setTimeout(r,ms));let child,socket,logs='',seq=0;const pending=new Map();
try{
 await new Promise(r=>server.listen(0,'127.0.0.1',r));const origin='http://127.0.0.1:'+server.address().port;
 child=spawn('/Applications/Firefox.app/Contents/MacOS/firefox',['--no-remote','--profile',profile,'--headless','--remote-debugging-port','0','about:blank'],{stdio:['ignore','pipe','pipe']});child.stdout.on('data',x=>logs+=x);child.stderr.on('data',x=>logs+=x);
 let endpoint;for(let i=0;i<150;i++){const m=logs.match(/WebDriver BiDi listening on (ws:\/\/[^\s]+)/);if(m){endpoint=m[1].replace(/\/$/,'')+'/session';break}await pause(100)}assert.ok(endpoint,logs);
 const WebSocket=createRequire(import.meta.url)('ws');socket=new WebSocket(endpoint);await new Promise((r,j)=>{socket.once('open',r);socket.once('error',j)});socket.on('message',data=>{const m=JSON.parse(data),p=pending.get(m.id);if(!p)return;pending.delete(m.id);m.type==='error'?p.reject(Error(JSON.stringify(m))):p.resolve(m.result)});
 const command=(method,params={})=>new Promise((resolve,reject)=>{const id=++seq;pending.set(id,{resolve,reject});socket.send(JSON.stringify({id,method,params}))});
 const session=await command('session.new',{capabilities:{alwaysMatch:{}}});assert.equal(resolve(session.capabilities['moz:profile']),profile);const context=(await command('browsingContext.getTree')).contexts[0].context;
 const evaluate=async(expression)=>{const r=await command('script.evaluate',{expression,target:{context},awaitPromise:true,resultOwnership:'none'});if(r.type!=='success')throw Error(JSON.stringify(r));return r.result.value};
 const go=async path=>command('browsingContext.navigate',{context,url:origin+path,wait:'complete'});
 const probe=async(id,key)=>{await evaluate(`(()=>{window.events=[];const target=document.getElementById(${JSON.stringify(id)});for(const type of ['keydown','keypress','keyup','click'])for(const capture of [true,false])document.addEventListener(type,e=>{if(e.target===target){const row={type:e.type,capture,trusted:e.isTrusted,key:e.key,prevented:e.defaultPrevented,disabled:target.disabled,matchesDisabled:target.matches(':disabled')};window.events.push(row);queueMicrotask(()=>row.after=e.defaultPrevented)}},capture);target.focus();return document.activeElement===target})()`);await command('input.performActions',{context,actions:[{type:'key',id:'probe',actions:[{type:'keyDown',value:key},{type:'keyUp',value:key}]}]});await pause(200);return JSON.parse(await evaluate('JSON.stringify({events:window.events,active:document.activeElement.id})'))};
 for(const [name,key] of [['enter','\uE007'],['space',' ']]){await go('/native');console.log(JSON.stringify({control:'native',name,...await probe('native',key)}));}
 await go('/');for(let i=0;i<100&&!await evaluate('!!document.querySelector("#language")&&!document.querySelector("#language").disabled');i++)await pause(100);await evaluate('(()=>{const e=document.querySelector("#language");e.value="en";e.dispatchEvent(new Event("input",{bubbles:true}));e.dispatchEvent(new Event("change",{bubbles:true}))})()');for(let i=0;i<100&&!await evaluate('document.querySelector("#sample").getClientRects().length>0&&!document.querySelector("#sample").disabled&&typeof document.querySelector("#sample").onclick==="function"');i++)await pause(100);assert.ok(await evaluate('document.querySelector("#sample").getClientRects().length>0&&!document.querySelector("#sample").disabled'));
 console.log(JSON.stringify({control:'sample',name:'enter',...await probe('sample','\uE007')}));
}finally{socket?.close();child?.kill();await new Promise(r=>server.close(r));await rm(profileRoot,{recursive:true,force:true})}
