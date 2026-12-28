import {createServer} from "node:http";
import {strict as assert} from "node:assert";
import {withStockFirefoxBidiV1} from "./firefox-bidi.ts";

const server=createServer((_req,res)=>{res.writeHead(200,{"content-type":"text/html"});res.end("<!doctype html><title>Capability probe</title>")});
await new Promise<void>(resolve=>server.listen(0,"127.0.0.1",resolve));
try{
 const address=server.address();if(!address||typeof address==="string")throw Error("Loopback server unavailable");
 await withStockFirefoxBidiV1(async browser=>{
  await browser.command("session.subscribe",{events:["network.beforeRequestSent","log.entryAdded"]});
  const tree=await browser.command("browsingContext.getTree",{}),context=tree.contexts[0].context;
  await browser.command("browsingContext.navigate",{context,url:`http://127.0.0.1:${address.port}/`,wait:"complete"});
  const result=await browser.command("script.evaluate",{expression:"(async()=>JSON.stringify({language:navigator.language,languages:navigator.languages,locale:Intl.DateTimeFormat().resolvedOptions().locale,secure:isSecureContext,webgl2:!!document.createElement('canvas').getContext('webgl2'),webgpu:!!(navigator.gpu && await navigator.gpu.requestAdapter()),width:innerWidth,height:innerHeight}))()",target:{context},awaitPromise:true,resultOwnership:"none"});
  if(result.type!=="success"||result.result.type!=="string")throw Error("Capability evaluation failed");
  const caps=JSON.parse(result.result.value);assert.equal(caps.secure,true);assert(caps.width>=800);assert(caps.height>=500);
  const screenshot=await browser.command("browsingContext.captureScreenshot",{context,origin:"viewport"}),bytes=Buffer.from(screenshot.data,"base64");
  assert(bytes.subarray(0,8).equals(Buffer.from([137,80,78,71,13,10,26,10])));
  console.log(JSON.stringify({firefox:caps,screenshotBytes:bytes.length}));
 });
}finally{await new Promise<void>(resolve=>server.close(()=>resolve()))}
