/** 🦊 Measures the native worker's WebAssembly prerequisites in stock Firefox. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

const driver=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs");
const source=readFileSync(driver,"utf8");
const served="const files=await snapshot();";
const begin=source.indexOf("  const until=async");
const end=source.lastIndexOf("} finally");
assert.ok(source.split(served).length===2 && begin!==-1 && end>begin);
const worker='self.postMessage({suspending:typeof WebAssembly.Suspending==="function",promising:typeof WebAssembly.promising==="function"})';
const expression=`new Promise((resolve,reject)=>{
  const worker=new Worker("/native-jspi-probe.js",{type:"module"});
  const finish=(complete,value)=>{clearTimeout(timer);worker.terminate();complete(value);};
  const timer=setTimeout(()=>finish(reject,Error("Module worker timed out")),5000);
  worker.onmessage=event=>finish(resolve,JSON.stringify(event.data));
  worker.onerror=event=>finish(reject,Error(event.message));
})`;
const action=`
  const jspi=JSON.parse(await evaluate(${JSON.stringify(expression)}));
  assert.equal(typeof jspi.suspending,"boolean");
  assert.equal(typeof jspi.promising,"boolean");
  console.log(JSON.stringify({version:session.capabilities.browserVersion,moduleWorker:true,jspi}));
`;
const contents=(source.slice(0,begin)+action+source.slice(end)).replace(served,served+'\nfiles.set("native-jspi-probe.js",Buffer.from('+JSON.stringify(worker)+'));');
plugin({name:"native-ifc-firefox-capability",setup(build){
  build.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents,loader:"js",resolveDir:dirname(driver)}));
}});
await import(pathToFileURL(driver).href);
