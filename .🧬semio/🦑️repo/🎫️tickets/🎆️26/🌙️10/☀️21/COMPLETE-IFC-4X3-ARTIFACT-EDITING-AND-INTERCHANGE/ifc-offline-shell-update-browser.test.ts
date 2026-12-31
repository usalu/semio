/** 🔄 Verifies that an offline-shell update preserves active editors and retires only its old cache. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";

const current=resolve(process.env.IFC_POC_TEST_DIR!);
const previous=process.env.IFC_PREVIOUS_OFFLINE_SHELL;
const digest=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex");
async function assets(directory:string){
  return readShellTestAssets(directory);
}
function previousVersion(source:Map<string,Buffer>){
  const copy=new Map(source);
  const app=source.get("app.js")!,oldApp=Buffer.concat([app,Buffer.from("\n// Release update control\n")]);
  copy.set("app.js",oldApp);
  const version=(data:Buffer)=>digest(data).slice(0,16);
  const loader=source.get("loader.js")!;
  const replace=(body:Buffer,prior:string,next:string)=>{
    const text=body.toString("utf8");
    expect(text.split(prior)).toHaveLength(2);
    return Buffer.from(text.replace(prior,next));
  };
  const oldLoader=replace(loader,version(app),version(oldApp));
  copy.set("loader.js",oldLoader);
  copy.set("index.html",replace(source.get("index.html")!,"loader.js?v="+version(loader),"loader.js?v="+version(oldLoader)));
  const [roster,,body]=source.get("offline.js")!.toString("utf8").split("\n",3);
  const assets=JSON.parse(roster!.slice("const IFC_OFFLINE_ASSETS=".length,-1)).map((row:{path:string;version?:string})=>{
    const data=copy.get(row.path)!;
    return {path:row.path,sha256:digest(data),bytes:data.length,version:["app.js","loader.js"].includes(row.path)?version(data):row.version};
  });
  const manifest=JSON.stringify(assets),pin=digest(Buffer.from(manifest));
  copy.set("offline.js",Buffer.from("const IFC_OFFLINE_ASSETS="+manifest+";\nconst IFC_OFFLINE_VERSION="+JSON.stringify(pin)+";\n"+body));
  return copy;
}

async function eventually(check:()=>Promise<boolean>,message:string){
  const limit=performance.now()+15000;
  while(performance.now()<limit){
    if(await check())return;
    await Bun.sleep(50);
  }
  throw Error(message);
}
async function setCacheWitness(page:Page){
  return page.evaluate(async()=>{
    const cache=await caches.open("foreign-independently-owned");
    await cache.put("/foreign-scope",new Response("separate cache"));
    return (await caches.keys()).find(key=>key.startsWith("ifc-editor-shell:"));
  });
}

test("new offline shell waits for the current editor and then removes only its predecessor",async()=>{
  const after=await assets(current);
  const before=previous?await assets(resolve(previous)):previousVersion(after);
  let active=before;
  const served=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
    const path=new URL(request.url).pathname.slice(1)||"index.html";
    const file=active.get(path);
    if(!file)return new Response("Not found",{status:404});
    const type=path.endsWith(".js")?"text/javascript":path.endsWith(".html")?"text/html":"application/octet-stream";
    return new Response(file,{headers:{"cache-control":"no-store","content-type":type}});
  }});
  const browser=await chromium.launch();
  try{
    const context=await browser.newContext();
    const page=await context.newPage();
    page.setDefaultTimeout(7500);
    await page.goto(served.url.href);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await eventually(()=>page.evaluate(async()=>{
      const record=await navigator.serviceWorker.getRegistration();
      return !!navigator.serviceWorker.controller&&record?.active?.state==="activated"&&!record.waiting;
    }),"Initial shell did not activate");
    const previousKey=await setCacheWitness(page);
    expect(previousKey).toBeTruthy();
    active=after;
    await page.evaluate(async()=>{
      const record=await navigator.serviceWorker.getRegistration();
      if(!record)throw Error("Missing offline shell");
      await record.update();
    });
    await eventually(()=>page.evaluate(async()=>{
      const record=await navigator.serviceWorker.getRegistration();
      return record?.waiting?.state==="installed"&&(await caches.keys()).filter(key=>key.startsWith("ifc-editor-shell:")).length===2;
    }),"Second shell did not wait for the active editor");
    const cachesDuringUpdate=await page.evaluate(()=>caches.keys());
    expect(cachesDuringUpdate.filter(key=>key.startsWith("ifc-editor-shell:"))).toHaveLength(2);
    for(const version of [before,after]){
      const source=version.get("app.js")!;
      const hash=await page.evaluate(async pin=>{
        const reply=await fetch("./app.js?v="+pin.slice(0,16));
        const digest=new Uint8Array(await crypto.subtle.digest("SHA-256",await reply.arrayBuffer()));
        return [...digest].map(byte=>byte.toString(16).padStart(2,"0")).join("");
      },digest(source));
      expect(hash).toEqual(digest(source));
    }
    await page.close();
    const opened=await context.newPage();
    await opened.goto(served.url.href);
    await opened.locator("#editor").waitFor({state:"visible"});
    await eventually(()=>opened.evaluate(async key=>{
      const names=await caches.keys();
      return !!navigator.serviceWorker.controller&&!names.includes(key)&&names.filter(name=>name.startsWith("ifc-editor-shell:")).length===1;
    },previousKey!),"Obsolete shell was not retired");
    expect(await opened.evaluate(async()=>(await (await caches.open("foreign-independently-owned")).match("/foreign-scope"))?.text())).toBe("separate cache");
  }finally{
    await browser.close();
    served.stop(true);
  }
},60000);
