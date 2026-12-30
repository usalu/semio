import {afterAll,beforeAll,expect,test} from "bun:test";
import {chromium,webkit,type Browser,type BrowserContext,type Page} from "playwright";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expectedBrowserStoreScenarioV1} from "../🎬️scenario/🟦️.ts";
import corpus from "../🧫️fixtures/🔣️.json" with {type:"json"};
import retained from "../retained-browser-attachment.json" with {type:"json"};

const origin="https://browser-store.test/",channel=process.env.SEMIO_TEST_BROWSER_CHANNEL;
let browser:Browser,context:BrowserContext,script="";
beforeAll(async()=>{
 const built=await Bun.build({entrypoints:[join(import.meta.dir,"🚪️page.ts")],target:"browser"});
 if(!built.success)throw new AggregateError(built.logs,"harness does not bundle");
 script=await built.outputs[0]!.text();
 browser=channel==="webkit"?await webkit.launch():await chromium.launch({channel});
},60_000);
afterAll(async()=>{await browser?.close();});

const tab=async():Promise<Page>=>{
 const page=await context.newPage();
 await page.route(origin+"**",route=>route.fulfill(route.request().url().endsWith("page.js")?{contentType:"text/javascript",body:script}:{contentType:"text/html",body:'<!doctype html><script type="module" src="page.js"></script>'}));
 await page.goto(origin);
 await page.waitForFunction(()=>"harness" in window);
 return page;
};
const call=<T>(page:Page,method:string,...args:unknown[]):Promise<T>=>page.evaluate(([name,values])=>(window as unknown as {harness:Record<string,(...args:unknown[])=>unknown>}).harness[name as string]!(...values as unknown[]),[method,args] as const) as Promise<T>;
const fresh=async():Promise<void>=>{await context?.close();context=await browser.newContext();};

test("the scenario holds on real IndexedDB",async()=>{
 await fresh();
 expect(await call(await tab(),"scenario","scenario",corpus.steps)).toEqual(expectedBrowserStoreScenarioV1(corpus.steps) as never);
},60_000);

test("a retained Block attachment reopens, survives a duplicated document, and releases only after the last purge",async()=>{
 await fresh();
 const page=await tab();
 const result=await call<{reopened:string;referenceCount:number;file:{root:string,byteSize:number}}>(page,"retainedAttachmentOpen","retained",retained);
 expect(result.reopened).toBe(retained.original);
 expect(result.file.byteSize).toBe(retained.byteSize);
 expect(result.referenceCount).toBe(retained.references);
 await page.reload();
 await page.waitForFunction(()=>"harness" in window);
 expect(await call(page,"retainedAttachmentCopy","retained",retained,result.file)).toEqual({
  afterReload:true,checkpoint:retained.checkpoint,exactAfterPurge:true,copy:retained.copy,holderCount:1,
  remaining:[retained.copy],retainedRoot:true,finalHolders:0,
 });
},60_000);

test("a confirmed write survives a reload, and a tab closed during a write keeps a whole revision",async()=>{
 await fresh();
 let page=await tab();
 expect(await call(page,"write","kept","confirmed",null)).toEqual({ok:true,revision:1});
 await page.reload();await page.waitForFunction(()=>"harness" in window);
 expect(await call(page,"read","kept")).toEqual({text:"confirmed",revision:1});
 await call(page,"writeWithoutWaiting","kept","x".repeat(4_000_000),1);
 await page.close();
 page=await tab();
 const found=await call<{text:string;revision:number}>(page,"read","kept");
 expect([["confirmed",1],["x".repeat(4_000_000),2]].some(([text,revision])=>found.text===text&&found.revision===revision)).toBe(true);
},60_000);

test("two tabs: a write is heard and a stale one is refused",async()=>{
 await fresh();
 const first=await tab(),second=await tab();
 await call(second,"read","tabs");
 expect(await call(first,"write","tabs","one",null)).toEqual({ok:true,revision:1});
 await second.waitForFunction(()=>(window as unknown as {harness:{seen():unknown[]}}).harness.seen().length>0);
 expect(await call(second,"seen")).toEqual([{id:"a",revision:1}]);
 expect(await call(second,"write","tabs","diverging",null)).toEqual({ok:false,reason:"conflict"});
},60_000);

test("two tabs in the same instant: exactly one edits",async()=>{
 await fresh();
 const tabs=[await tab(),await tab()];
 const roles=await Promise.all(tabs.map(page=>call<string>(page,"claim","instant")));
 expect(roles.sort()).toEqual(["editor","viewer"]);
},60_000);

test("a newer database closes the open store and is refused afterwards",async()=>{
 await fresh();
 const first=await tab(),second=await tab();
 await call(first,"write","versions","one",null);
 await call(second,"newer","versions");
 expect(await call(first,"outdated","versions")).toBe(true);
 expect(await call(first,"retired")).toBe(1);
 expect(await call(first,"write","versions","two",1)).toEqual({ok:false,reason:"outdated"});
 expect(await call(second,"refusal","versions")).toBe("newer");
},60_000);

test("a full browser storage is said as such and the confirmed revision stays",async()=>{
 await context?.close();
 const profile=mkdtempSync(join(tmpdir(),"semio-quota-"));
 let quotaContext:BrowserContext|undefined;
 try {
  quotaContext=await chromium.launchPersistentContext(profile,{headless:true,channel:channel==="webkit"?undefined:channel});
  context=quotaContext;
  const page=await tab(),session=await context.newCDPSession(page);
  await session.send("Storage.overrideQuotaForOrigin",{origin:origin.slice(0,-1),quotaSize:200_000});
  expect(await call(page,"write","quota","confirmed",null)).toEqual({ok:true,revision:1});
  expect(await call(page,"writeRandom","quota",8_000_000,1)).toEqual({ok:false,reason:"quota"});
  expect(await call(page,"read","quota")).toEqual({text:"confirmed",revision:1});
 } finally {
  try { await quotaContext?.close(); }
  finally { rmSync(profile,{recursive:true,force:true}); }
 }
},60_000);

test("an image kept for a document is there after a reload",async()=>{
 await fresh();
 const page=await tab(),hashes=await call<string[]>(page,"keepImage");
 expect(hashes.length).toBeGreaterThan(0);
 await page.reload();await page.waitForFunction(()=>"harness" in window);
 expect(await call(page,"image",hashes)).toEqual(hashes.map(()=>true));
},60_000);

const pair=async(name:string):Promise<[Page,Page]>=>{
 await fresh();
 const old=await tab(),next=await tab();
 expect(await call(old,"claim",name)).toBe("editor");
 expect(await call(old,"edit","stored")).toEqual({ok:true,revision:1});
 expect(await call(next,"claim",name)).toBe("viewer");
 return [old,next];
};

test("handover: the old tab stores the edit still on its way before the new one opens that revision",async()=>{
 const [old,next]=await pair("handover");
 await call(old,"editLate","the edit on its way");
 expect(await call(next,"takeOver","handover")).toBe("editor");
 expect(await call(next,"shown")).toBe("the edit on its way");
 expect(await call(old,"told")).toEqual(["asked","handed over"]);
 expect(await call(old,"edit","too late")).toEqual({ok:false,reason:"follower"});
},60_000);

test("handover: an old tab that cannot store keeps the document and its change",async()=>{
 const [old,next]=await pair("busy");
 await call(old,"refuseStorage","only here");
 expect(await call(next,"takeOver","busy")).toBe("busy");
 expect([await call(old,"shown"),await call(old,"told")]).toEqual(["only here",["asked"]]);
},60_000);

test("handover: a tab that does not answer is replaced by force, and on waking keeps its change without overwriting",async()=>{
 const [old,next]=await pair("frozen");
 await call(old,"stall",4_000);
 expect(await call(next,"takeOver","frozen")).toBe("editor");
 expect(await call(next,"edit","by the new tab")).toEqual({ok:true,revision:2});
 await old.waitForFunction(()=>(window as unknown as {harness:{told():string[]}}).harness.told().includes("lost"),undefined,{polling:200,timeout:15_000});
 expect(await call(old,"edit","unsaved in the old tab")).toEqual({ok:false,reason:"follower"});
 expect([await call(old,"shown"),(await call<{text:string}>(next,"read","frozen")).text]).toEqual(["unsaved in the old tab","by the new tab"]);
},60_000);

test("a file is saved by download and opened by upload where there is no picker",async()=>{
 await fresh();
 const page=await tab();
 const [download]=await Promise.all([page.waitForEvent("download"),call(page,"download","plan","bytes of a plan")]);
 expect(download.suggestedFilename()).toBe("plan.semio-document");
 expect(await Bun.file(await download.path()).text()).toBe("bytes of a plan");
 const choosing=page.waitForEvent("filechooser"),reading=call(page,"upload");
 await (await choosing).setFiles({name:"plan.semio-document",mimeType:"application/octet-stream",buffer:Buffer.from("bytes of a plan")});
 const opened=await reading;
 expect(opened).toEqual({name:"plan.semio-document",text:"bytes of a plan"});
},60_000);


test("a delayed thumbnail from another tab cannot replace the current saved head",async()=>{
 await fresh();
 const old=await tab(),next=await tab();
 await call(old,"write","thumbnail-authority","first",null);
 expect(await call(old,"capture","thumbnail-authority")).toBe(1);
 expect(await call(old,"thumbnail","thumbnail-authority","old picture")).toBe(true);
 await call(next,"write","thumbnail-authority","second",1);
 expect(await call(next,"capture","thumbnail-authority")).toBe(2);
 expect(await call(next,"thumbnail","thumbnail-authority","new picture")).toBe(true);
 expect(await call(old,"thumbnail","thumbnail-authority","delayed picture")).toBe(false);
 expect(await call(next,"readThumbnail","thumbnail-authority")).toBe("new picture");
},60_000);
