/** 🧰 Verifies malformed worker requests leave the native session and export intact. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium} from "playwright";
import {candidate,closeStaticSite,inventory,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";

test("the emitted edition worker explicitly refuses invalid request envelopes and commands",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc");
  const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.evaluate(()=>{
      const input=document.createElement("input");
      input.id="request-witness";
      input.type="file";
      document.body.append(input);
    });
    await page.locator("#request-witness").setInputFiles(fixture);
    const observed=await page.evaluate(async()=>{
      const file=document.querySelector<HTMLInputElement>("#request-witness")!.files![0]!;
      const url=new URL("./edition-worker.js",location.href);
      url.searchParams.set("v",document.documentElement.dataset.ifcWorkerVersion!);
      const worker=new Worker(url,{type:"module"});
      const request=(input:unknown)=>new Promise<any>((resolve,reject)=>{
        const timeout=setTimeout(()=>reject(Error("edition request did not settle")),10000);
        worker.onmessage=({data})=>{
          if(data.kind==="progress")return;
          clearTimeout(timeout);
          resolve(data);
        };
        worker.onerror=event=>{event.preventDefault();clearTimeout(timeout);resolve({kind:"worker-error",message:event.message});};
        worker.postMessage(input);
      });
      try{
        const open=await request({kind:"open",edition:"IFC2X3",source:file,preview:false,replay:[]});
        if(open.kind!=="opened")throw Error("edition owner unavailable");
        const revision=open.state.revision;
        const unknown=await request({kind:"unknown-command",revision});
        const malformed=await request(null);
        const nonString=await request({kind:51,revision});
        const output=await request({kind:"export",revision});
        return {unknown:unknown.kind,malformed:malformed.kind,nonString:nonString.kind,export:output.kind,bytes:await output.file?.text()};
      }finally{worker.terminate();}
    });
    expect(observed.unknown).toBe("error");
    expect(observed.malformed).toBe("error");
    expect(observed.nonString).toBe("error");
    expect(observed.export).toBe("exported");
    expect(observed.bytes).toBe(await Bun.file(fixture).text());
  }finally{await browser.close();await closeStaticSite(server)}
},30000);
