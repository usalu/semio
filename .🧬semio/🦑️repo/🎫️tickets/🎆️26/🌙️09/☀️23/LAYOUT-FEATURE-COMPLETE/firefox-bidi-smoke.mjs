/** 🦊 Checks Pages in the locally installed Firefox over WebDriver BiDi. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
const target=process.argv[2];
assert.ok(target, "Pass a Pages directory or held loopback URL");
const loopback=target.startsWith("http://127.0.0.1:") ? new URL(target) : null;
assert.ok(loopback === null || (loopback.hostname === "127.0.0.1" && !loopback.username && !loopback.password));
const site=loopback ? null : resolve(target), profile=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/🗑️generated/firefox-bidi-profile");
await mkdir(profile,{recursive:true});
await writeFile(join(profile,"user.js"),'user_pref("intl.accept_languages", "en-US,en");\n');
let browser,server,socket;
try {
 const host=site ? await serveStaticSite(site) : null;
 server=host?.server;
 browser=spawn("/Applications/Firefox.app/Contents/MacOS/firefox",["-headless","-no-remote","-profile",profile,"--remote-debugging-port","0","about:blank"],{stdio:["ignore","pipe","pipe"]});
 const endpoint=await new Promise((resolve,reject)=>{let output="";const timer=setTimeout(()=>reject(new Error("BiDi timeout: "+output)),15000);browser.on("exit",code=>{clearTimeout(timer);reject(new Error("Firefox exited "+code+": "+output))});for(const stream of [browser.stdout,browser.stderr])stream.on("data",chunk=>{output+=chunk;const match=output.match(/WebDriver BiDi listening on (ws:\/\/[^\s]+)/);if(match){clearTimeout(timer);resolve(match[1])}})});
 socket=new WebSocket(endpoint.replace(/\/$/, "") + "/session");await new Promise((resolve,reject)=>{socket.onopen=resolve;socket.onerror=reject});
 let id=0;const pending=new Map();
 socket.onmessage=({data})=>{const message=JSON.parse(data),call=pending.get(message.id);if(!call)return;pending.delete(message.id);message.type==="error"?call.reject(new Error(JSON.stringify(message))):call.resolve(message.result)};
 const send=(method,params)=>new Promise((resolve,reject)=>{const key=++id;pending.set(key,{resolve,reject});socket.send(JSON.stringify({id:key,method,params}))});
 await send("session.new",{capabilities:{}});
 const {context}=await send("browsingContext.create",{type:"tab"});
 await send("browsingContext.setViewport",{context,viewport:{width:1440,height:1000},devicePixelRatio:1});
 await send("browsingContext.navigate",{context,url:host?.origin ?? loopback.href,wait:"interactive"});
 const deadline=Date.now()+180000;let state;
 while(Date.now()<deadline){
  const response=await send("script.evaluate",{expression:`(() => { const canvas=document.querySelector('[data-surface-id*="blueprint"] canvas:not([aria-hidden="true"])'); const r=canvas?.getBoundingClientRect(); return JSON.stringify({ready:document.documentElement.dataset.semioOsReady,error:document.documentElement.getAttribute("data-semio-os-error"),lang:document.documentElement.lang,width:r?.width,height:r?.height,isolated:crossOriginIsolated}); })()`,target:{context},awaitPromise:true});
  state=JSON.parse(response.result.value);if(state.error||state.ready==="layout"&&state.width>100&&state.height>100)break;
  await new Promise(resolve=>setTimeout(resolve,300));
 }
 assert.equal(state.error,null);assert.equal(state.ready,"layout");assert.equal(state.lang,"en");assert.equal(state.isolated,false);assert.ok(state.width>100&&state.height>100);
 console.log(JSON.stringify({browser:"installed Firefox BiDi",state}));await send("session.end",{});
} finally {
 socket?.close();if(browser&&browser.exitCode===null){browser.kill("SIGTERM");await new Promise(resolve=>browser.once("exit",resolve))}
 server?.closeAllConnections();if(server)await new Promise(resolve=>server.close(resolve));await rm(profile,{recursive:true,force:true});
}
