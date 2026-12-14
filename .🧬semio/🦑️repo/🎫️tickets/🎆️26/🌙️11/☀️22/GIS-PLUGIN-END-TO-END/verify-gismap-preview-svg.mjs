import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {setTimeout as pause} from "node:timers/promises";
import {mkdtemp,readFile,rm} from "node:fs/promises";
import {registerHooks} from "node:module";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const isolated="data:text/javascript,"+encodeURIComponent('export function isEditedArtifactFrontierV1(){throw Error("Document frontier dependency is outside the preview test")}');
registerHooks({resolve(specifier,context,next){return specifier==="@semio-tech/framework/document/check-in"?{url:isolated,shortCircuit:true}:next(specifier,context);}});
const {parseGisMapInferencePreviewV1,projectGisMapInferencePreviewOverlayV1}=await import(pathToFileURL(resolve("✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/💡️inference/🧬️schema/🟦️.ts")).href);
const corpus=JSON.parse(await readFile("✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/💡️inference/🧪️tests/🪞️preview/🔣️.json","utf8"));
async function fetchChrome(port) {
 const response=await fetch(`http://127.0.0.1:${port}/json/list`,{signal:AbortSignal.timeout(2000)});
 assert(response.ok);
 const pages=await response.json();
 const page=pages.find(candidate=>candidate.type==="page");
 assert.match(page?.webSocketDebuggerUrl??"",/^ws:\/\/127\.0\.0\.1:/u);
 return page.webSocketDebuggerUrl;
}

async function evaluate(url,expression){
 const channel=new WebSocket(url);
 try{
  return await new Promise((resolve,reject)=>{
   const deadline=setTimeout(()=>reject(Error("DevTools evaluation timed out")),5000);
   channel.addEventListener("open",()=>channel.send(JSON.stringify({id:1,method:"Runtime.evaluate",params:{expression,returnByValue:true}})),{once:true});
   channel.addEventListener("error",event=>{clearTimeout(deadline);reject(Error("DevTools connection failed",{cause:event}));},{once:true});
   channel.addEventListener("message",event=>{
    const packet=JSON.parse(String(event.data));
    if(packet.id!==1)return;
    clearTimeout(deadline);
    if(packet.error||packet.result.exceptionDetails)reject(Error(JSON.stringify(packet.error??packet.result.exceptionDetails)));
    else resolve(packet.result.result.value);
   });
  });
 }finally{channel.close();}
}
const temporary=await mkdtemp(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/gismap-preview-svg-");
let browser;
try{
 const cases=corpus.cases.filter(row=>row.valid).map(({name,bounds:[west,south,east,north]})=>{
  const preview=parseGisMapInferencePreviewV1({schema:"semio.hub.gis-map-inference-preview/v1",jobId:corpus.jobId,proposalHash:corpus.proposalHash,regionId:"inference-"+corpus.jobId,ring:[[west,south],[east,south],[east,north],[west,north],[west,south]]});
  const data=projectGisMapInferencePreviewOverlayV1(preview);
  const marker=data.point ? `<circle cx="${data.point[0]}" cy="${data.point[1]}" r="3" />` : `<path d="${data.path}" stroke="black" />`;
  return {name,width:east-west,height:north-south,svg:`<svg width="100" height="100" viewBox="${data.viewBox}">${marker}</svg>`};
 });
 const chrome=process.env.SEMIO_BROWSER_EXECUTABLE??"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
 const profile=resolve(temporary,"chrome");
 browser=spawn(chrome,["--headless","--disable-gpu","--disable-background-networking","--no-first-run","--user-data-dir="+profile,"--remote-debugging-address=127.0.0.1","--remote-debugging-port=0","about:blank"],{stdio:"ignore"});
 const stopped=new Promise((resolve,reject)=>{browser.once("error",reject);browser.once("close",()=>resolve());});
 void stopped.catch(()=>{});
 let port;
 for(let attempt=0;attempt<80&&!port;attempt++){
  if(browser.exitCode!==null)throw Error("Chrome exited before DevTools readiness with status "+browser.exitCode);
  try{port=Number((await readFile(join(profile,"DevToolsActivePort"),"utf8")).split("\n")[0]);}
  catch(error){if(error.code!=="ENOENT")throw error;}
  if(!port)await pause(150);
 }
 assert(Number.isSafeInteger(port)&&port>0&&port<65536,"Chrome DevTools port required");
 const ws=await fetchChrome(port);
 const markup=cases.map(x=>x.svg).join("");
 const metrics=await evaluate(ws,`(() => {
  document.body.innerHTML=${JSON.stringify(markup)};
  return [...document.querySelectorAll('svg')].map(svg=>{
   const shape=svg.firstElementChild,{x,y,width,height}=shape.getBBox();
   return {shape:shape.localName,x,y,width,height};
  });
 })()`);
 assert.equal(metrics.length,cases.length);
 cases.forEach(({name,width,height},index)=>{
  const geometry=metrics[index],span=Math.max(width,height);
  if(!span){assert.deepEqual(geometry,{shape:"circle",x:47,y:47,width:6,height:6},name);return;}
  assert.equal(geometry.shape,"path",name);
  assert(Math.abs(geometry.width-100*width/span)<1e-4,name+" width");
  assert(Math.abs(geometry.height-100*height/span)<1e-4,name+" height");
  assert(Math.abs(geometry.x+geometry.width/2-50)<1e-4,name+" centered x");
  assert(Math.abs(geometry.y+geometry.height/2-50)<1e-4,name+" centered y");
 });
 console.log(JSON.stringify({verifiedSvgCases:metrics.length,portrait:metrics[1],point:metrics.at(-1)}));
}finally{
 if(browser&&browser.exitCode===null){browser.kill("SIGTERM");await Promise.race([new Promise(resolve=>browser.once("close",resolve)),pause(1500)]);}
 await rm(temporary,{recursive:true,force:true});
}
