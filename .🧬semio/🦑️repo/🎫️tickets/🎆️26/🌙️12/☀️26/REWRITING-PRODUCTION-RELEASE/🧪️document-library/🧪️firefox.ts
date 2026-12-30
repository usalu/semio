import assert from "node:assert/strict";
import { constants } from "node:fs";
import { cp, mkdir, mkdtemp, readdir, rm, rmdir } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const entry = fileURLToPath(new URL("./🟦️.tsx", import.meta.url));
const bundle = await Bun.build({entrypoints:[entry],target:"browser",format:"esm",minify:true,define:{"import.meta.vitest":"false"}});
if (!bundle.success) throw new AggregateError(bundle.logs,"Document Library fixture did not link");
const html = '<!doctype html><html lang="en"><meta charset="utf-8"><div id="root"></div><script type="module" src="/fixture.js"></script></html>';
const server = Bun.serve({hostname:"127.0.0.1",port:0,fetch(request) {
  return new URL(request.url).pathname === "/fixture.js" ? new Response(bundle.outputs[0],{headers:{"content-type":"text/javascript"}}) : new Response(html,{headers:{"content-type":"text/html"}});
}});
const generated = fileURLToPath(new URL("../🗑️generated",import.meta.url));
await mkdir(generated,{recursive:true});
const scratch=await mkdtemp(join(generated,"library-firefox-"));
let browser: ReturnType<typeof Bun.spawn> | undefined;
let socket: WebSocket | undefined;
try {
  const app = join(scratch,"F.app");
  for (const entry of await readdir("/Applications/Firefox.app",{recursive:true})) assert.ok(join(app,entry).length<=256,"Firefox bundle exceeds the path limit");
  await cp("/Applications/Firefox.app",app,{recursive:true,verbatimSymlinks:true,mode:constants.COPYFILE_FICLONE});
  const profile=join(scratch,"p"); await mkdir(profile);
  browser=Bun.spawn([join(app,"Contents","MacOS","firefox"),"--no-remote","--profile",profile,"--remote-debugging-port=0","about:blank"],{stdin:"ignore",stdout:"pipe",stderr:"pipe"});
  const endpoint=Promise.withResolvers<string>(), tails: string[]=[];
  async function observe(stream: ReadableStream<Uint8Array>, index: number) {
    const reader=stream.getReader(),decode=new TextDecoder(); tails[index]="";
    while(true){const {done,value}=await reader.read();if(done)break;tails[index]=(tails[index]+decode.decode(value,{stream:true})).slice(-3000);const match=tails[index].match(/WebDriver BiDi listening on (ws:\/\/(?:127\.0\.0\.1|localhost|\[::1\]):\d+)/iu);if(match)endpoint.resolve(match[1]!);}
  }
  void Promise.all([observe(browser.stdout as ReadableStream<Uint8Array>,0),observe(browser.stderr as ReadableStream<Uint8Array>,1)]).then(()=>endpoint.reject(new Error("Firefox exited before BiDi: "+tails.join("\n"))),endpoint.reject);
  const timeout=setTimeout(()=>endpoint.reject(new Error("Firefox BiDi unavailable: "+tails.join("\n"))),25000);
  let address: string;try{address=await endpoint.promise;}finally{clearTimeout(timeout);}
  socket=new WebSocket(address+"/session");const ws=socket;
  await new Promise<void>((ready,fail)=>{ws.addEventListener("open",()=>ready(),{once:true});ws.addEventListener("error",()=>fail(new Error("Firefox BiDi connection failed")),{once:true});});
  let next=0;const errors: string[]=[];
  ws.addEventListener("message",event=>{const r=JSON.parse(String(event.data));if(r.method==="log.entryAdded"&&r.params.level==="error")errors.push(String(r.params.text).slice(0,512));});
  async function send(method:string,params:Record<string,unknown>={}) {
    const id=++next;
    return await new Promise<any>((ready,fail)=>{const timer=setTimeout(()=>{ws.removeEventListener("message",receive);fail(new Error("BiDi timeout: "+method));},20000);
      function receive(event:MessageEvent){const r=JSON.parse(String(event.data));if(r.id!==id)return;clearTimeout(timer);ws.removeEventListener("message",receive);if(r.type==="error")fail(new Error(method+": "+r.error+" "+r.message));else ready(r.result);}
      ws.addEventListener("message",receive);ws.send(JSON.stringify({id,method,params}));
    });
  }
  const session=await send("session.new",{capabilities:{alwaysMatch:{browserName:"firefox"}}});
  await send("session.subscribe",{events:["log.entryAdded"]});
  const {context}=await send("browsingContext.create",{type:"tab"});
  await send("browsingContext.navigate",{context,url:server.url.href,wait:"interactive"});
  async function evaluate(expression:string,awaitPromise=false):Promise<any>{
    const r=await send("script.evaluate",{expression,target:{context},awaitPromise});
    if(r.type!=="success")throw new Error(JSON.stringify(r.exceptionDetails));
    return r.result.value;
  }
  async function wait(expression:string,label:string){
    const until=performance.now()+20000;
    while(performance.now()<until){if(await evaluate(expression))return;await Bun.sleep(100);}
    throw new Error(label+": "+await evaluate("document.body.innerText")+" "+errors.join("\n"));
  }
  const button=(name:string,root="document") => '[...'+root+'.querySelectorAll("button")].find(b => b.textContent.trim()==='+JSON.stringify(name)+' || b.getAttribute("aria-label")==='+JSON.stringify(name)+')';
  await wait('typeof window.seed === "function" && !!('+button("Document library")+')',"fixture ready");
  await evaluate('window.seed("River")',true);
  await evaluate('window.resume(); true');
  await wait('!!document.querySelector("[data-semio-document-switch] progress") && document.querySelector("[data-semio-document-switch] progress").value === 1 && document.querySelector("[data-semio-document-switch] progress").max === 4',"startup progress");
  await evaluate('document.querySelector("[data-semio-document-switch] button").focus();true');
  await send("input.performActions",{context,actions:[{type:"key",id:"keyboard",actions:[{type:"keyDown",value:"\uE00C"},{type:"keyUp",value:"\uE00C"}]}]});
  await wait('window.boot.finished',"startup cancellation");
  assert.equal(await evaluate('window.boot.destroyed'),1);assert.equal(await evaluate('window.boot.reopened'),false);
  await evaluate('(()=>{const b=('+button("Document library")+');b.focus();b.click();return true})()');
  await wait('!!document.querySelector("dialog[open]") && document.body.innerText.includes("River")',"library and seed");
  await send("input.performActions",{context,actions:[{type:"key",id:"keyboard",actions:[{type:"keyDown",value:"\uE00C"},{type:"keyUp",value:"\uE00C"}]}]});
  await wait('!document.querySelector("dialog[open]")',"library Escape");
  await wait('document.activeElement === ('+button("Document library")+')',"focus restoration");
  await evaluate('window.keepOpen()',true);
  await wait('!!('+button("Current: River")+')',"active title");
  await evaluate('('+button("Current: River")+').click();true');
  await wait('!!document.querySelector("dialog[open] input")',"rename input");
  await evaluate('(()=>{const e=document.querySelector("dialog[open] input");Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"value").set.call(e,"River delta");e.dispatchEvent(new Event("input",{bubbles:true}));return true})()');
  await evaluate('('+button("Rename","document.querySelector(\x27dialog[open]\x27)")+').click();true');
  await wait('!!('+button("Current: River delta")+') && !!('+button("River delta","document.querySelector(\x27dialog[open]\x27)")+')',"renamed title");
  await evaluate('window.closeEditor()',true);
  await evaluate('('+button("Delete River delta","document.querySelector(\x27dialog[open]\x27)")+').click();true');
  await evaluate('('+button("Cancel","document.querySelector(\x27dialog[open]\x27)")+').click();true');
  await wait('!!('+button("River delta","document.querySelector(\x27dialog[open]\x27)")+')',"cancel deletion");
  await evaluate('('+button("Delete River delta","document.querySelector(\x27dialog[open]\x27)")+').click();true');
  await evaluate('('+button("Delete","document.querySelector(\x27dialog[open]\x27)")+').click();true');
  await wait('document.body.innerText.includes("No documents saved in this library.")',"confirmed deletion");
  await send("browsingContext.reload",{context,wait:"interactive"});
  await wait('!!('+button("Document library")+')',"reloaded fixture");
  await evaluate('('+button("Document library")+').click();true');
  await wait('document.body.innerText.includes("No documents saved in this library.")',"deletion persisted after reload");
  await evaluate('('+button("Close","document.querySelector(\x27dialog[open]\x27)")+').click();true');
  await evaluate('('+button("Deutsch")+').click();true');
  await evaluate('('+button("Dokumentbibliothek")+').click();true');
  await wait('document.body.innerText.includes("In dieser Bibliothek sind keine Dokumente gespeichert.")',"German empty state");
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({fixture:"isolated Document Library",browser:"firefox",version:session.capabilities.browserVersion,startup:"progress and Escape",focus:"restored",rename:"River delta",deletion:"cancelled, confirmed and reloaded",german:true}));
  await send("session.end");
} finally {
  socket?.close();server.stop(true);
  if(browser){browser.kill();const timer=setTimeout(()=>browser?.kill("SIGKILL"),5000);try{await browser.exited;}finally{clearTimeout(timer);}}
  await rm(scratch,{recursive:true,force:true,maxRetries:3,retryDelay:100});
  await rmdir(generated).catch(()=>undefined);
}
