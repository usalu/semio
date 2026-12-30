import {spawn} from "node:child_process";
import {mkdtemp, mkdir, rm} from "node:fs/promises";
import {createServer} from "node:http";
import {join, dirname} from "node:path";
import {fileURLToPath} from "node:url";
import assert from "node:assert/strict";

const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
await mkdir(generated, {recursive:true});
const profile = await mkdtemp(join(generated, "firefox-bidi-profile-"));
const server = createServer((req,res) => {res.writeHead(200,{"content-type":"text/html; charset=utf-8", "content-security-policy":"default-src 'none'; script-src 'unsafe-inline'"}); res.end(`<!doctype html><title>BiDi control</title><button id="action" onclick="document.body.dataset.clicked='yes'">Control</button>`);});
let child, socket, log="", next=0;
const pending=new Map();
const timeout = setTimeout(()=>{console.error("control deadline exceeded"); child?.kill("SIGTERM"); process.exitCode=1; for(const item of pending.values()) item.reject(Error("deadline"));},30000);
try {
 await new Promise((ok,fail)=>{server.once("error",fail);server.listen(0,"127.0.0.1",ok)});
 child=spawn("/Applications/Firefox.app/Contents/MacOS/firefox",["-headless","-no-remote","-profile",profile,"--remote-debugging-port","0"],{stdio:["ignore","pipe","pipe"]});
 const port=await new Promise((ok,fail)=>{
  const failEarly=(code,signal)=>fail(Error(`Firefox exited before BiDi endpoint: code=${code} signal=${signal}; output=${log.trim()}`));
  child.once("error",fail);child.once("exit",failEarly);
  for(const stream of [child.stdout,child.stderr]) stream.on("data",data=>{log=(log+data.toString()).slice(-12000);const match=log.match(/WebDriver BiDi listening on ws:\/\/127\.0\.0\.1:(\d+)/);if(match){child.off("exit",failEarly);ok(Number(match[1]))}});
 });
 socket=new WebSocket(`ws://127.0.0.1:${port}/session`);
 await new Promise((ok,fail)=>{socket.addEventListener("open",ok,{once:true});socket.addEventListener("error",fail,{once:true})});
 socket.addEventListener("message",event=>{const message=JSON.parse(event.data);const item=pending.get(message.id);if(!item)return;pending.delete(message.id);message.type==="error"?item.reject(Error(JSON.stringify(message))):item.resolve(message.result)});
 const call=(method,params)=>new Promise((resolve,reject)=>{const id=++next;pending.set(id,{resolve,reject});socket.send(JSON.stringify({id,method,params}))});
 const session=await call("session.new",{capabilities:{alwaysMatch:{}}});
 const context=(await call("browsingContext.create",{type:"tab"})).context;
 await call("browsingContext.navigate",{context,url:`http://127.0.0.1:${server.address().port}/`,wait:"complete"});
 const result=await call("script.evaluate",{expression:"document.querySelector('#action').click(); document.body.dataset.clicked",target:{context},awaitPromise:false});
 assert.equal(result.type,"success");assert.equal(result.result.value,"yes");
 console.log(JSON.stringify({status:"passed",browserName:session.capabilities.browserName,browserVersion:session.capabilities.browserVersion,bidiPort:port,observed:result.result.value}));
 await call("session.end",{});
} catch(error) {console.error(String(error));process.exitCode=1} finally {
 clearTimeout(timeout);socket?.close();child?.stdout?.destroy();child?.stderr?.destroy();
 if(child && child.exitCode===null && child.signalCode===null){child.kill("SIGTERM");await Promise.race([new Promise(ok=>child.once("exit",ok)),new Promise(ok=>setTimeout(ok,3000))]);if(child.exitCode===null && child.signalCode===null){child.kill("SIGKILL");await new Promise(ok=>child.once("exit",ok))}}
 await new Promise(ok=>server.close(ok));await rm(profile,{recursive:true,force:true});
}
