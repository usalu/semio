/** ⏱️ Measures cold language activation and the first visible sample frame in compiled Chromium. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";

const [candidate,pin]=process.argv.slice(2);
const directory=resolve(candidate);
const sha=data=>createHash("sha256").update(data).digest("hex");
const receipt=await readFile(resolve(directory,".ifc-poc.json"));
assert.equal(sha(receipt),pin);
for(const row of JSON.parse(receipt).files)assert.equal(sha(await readFile(resolve(directory,row.path))),row.sha256);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
let browser;
try {
  browser=await chromium.launch();
  const observations=[];
  for(const slowdown of [1,4]) {
    for(let trial=0;trial<5;trial++){
      const context=await browser.newContext({viewport:{width:1280,height:900}});
      try {
        const page=await context.newPage();
        const cdp=await context.newCDPSession(page);
        await cdp.send("Emulation.setCPUThrottlingRate",{rate:slowdown});
        await cdp.send("Network.enable");
        await cdp.send("Network.setCacheDisabled",{cacheDisabled:true});
        await page.goto(origin);
        const row=await page.evaluate(async () => {
          const language=document.querySelector("#language");
          const editor=document.querySelector("#editor");
          const png=document.querySelector("#download-preview");
          const wait=async ready=>{
            const deadline=performance.now()+15000;
            while(!ready()){
              if(performance.now()>deadline)throw Error("Viewport startup timed out");
              await new Promise(resolve=>requestAnimationFrame(resolve));
            }
          };
          const before=performance.now();
          language.value="en";
          language.dispatchEvent(new Event("change",{bubbles:true}));
          await wait(()=>!editor.hidden);
          const editorReady=performance.now();
          document.querySelector("#sample").click();
          await wait(()=>!png.disabled);
          const painted=performance.now();
          const canvas=document.querySelector("#view");
          const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;
          if (!pixels.some((value,index)=>index%4===3&&value>0))throw Error("The visible sample frame lacks geometry");
          const module=performance.getEntriesByType("resource").find(row=>new URL(row.name).pathname.endsWith("/app.js"));
          return {editor:editorReady-before,frame:painted-editorReady,moduleTransfer:module?.transferSize,moduleFetch:module?.duration};
        });
        observations.push({slowdown,trial,...row});
      } finally {await context.close();}
    }
  }
  console.log(JSON.stringify({pin,browser:browser.version(),observations}));
} finally {
  await browser?.close();
  await closeStaticSite(server);
}
