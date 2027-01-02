import {chromium} from "playwright";
import {readFile} from "node:fs/promises";
const fixture=JSON.parse(await readFile(process.argv[2],"utf8"));
const server=Bun.serve({port:0,fetch:()=>new Response("ok")});
const browser=await chromium.launch({headless:true,executablePath:process.env.CHROMIUM_PATH??chromium.executablePath()});
try {
 const page=await browser.newPage();await page.goto(`http://127.0.0.1:${server.port}`);
 const results=await page.evaluate(async fixture=>{
  const encoder=new TextEncoder(),hex=bytes=>Array.from(new Uint8Array(bytes),n=>n.toString(16).padStart(2,"0")).join("");
  const results=[];
  for(const row of fixture.cases){
   const hash=hex(await crypto.subtle.digest("SHA-256",encoder.encode(row.source)));
   const seed=encoder.encode(hash),prefix=encoder.encode("semio.draw.image-batch/v1layer"),data=new Uint8Array(prefix.length+8+seed.length+8),view=new DataView(data.buffer);
   data.set(prefix);view.setBigUint64(prefix.length,BigInt(seed.length));data.set(seed,prefix.length+8);view.setBigUint64(prefix.length+8+seed.length,0n);
   results.push({hash,rootId:"layer-"+hex(await crypto.subtle.digest("SHA-256",data))});
  }return results;
 },fixture);
 for(let i=0;i<results.length;i++)if(results[i].hash!==fixture.cases[i].sha256||results[i].rootId!==fixture.cases[i].rootId)throw Error(`digest mismatch ${i}`);
 console.log(results);
}finally{await browser.close();server.stop();}
