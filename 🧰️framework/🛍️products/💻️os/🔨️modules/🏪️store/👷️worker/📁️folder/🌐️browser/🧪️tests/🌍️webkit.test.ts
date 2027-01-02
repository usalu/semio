import {expect,test} from "bun:test";
import {webkit,chromium} from "playwright";
import {join} from "node:path";

for(const [name,engine,options] of [["WebKit",webkit,{}],["Chrome",chromium,{channel:"chrome"}]] as const)test(`${name} commits and reads a browser folder archive`,async()=>{
 const built=await Bun.build({entrypoints:[join(import.meta.dir,"🌍️page.ts"),join(import.meta.dir,"🌍️worker.ts")],target:"browser"});
 if(!built.success)throw new AggregateError(built.logs);
 const script=await built.outputs[0]!.text(),workerScript=await built.outputs[1]!.text(),browser=await engine.launch({headless:true,...options}),context=await browser.newContext(),page=await context.newPage();
 const errors:string[]=[];page.on("console",message=>{if(message.type()==="error")errors.push(message.text());});
 await page.route("https://folder.test/**",route=>route.fulfill(route.request().url().endsWith("page.js")?{contentType:"text/javascript",body:script}:route.request().url().endsWith("worker.js")?{contentType:"text/javascript",body:workerScript}:{contentType:"text/html",body:'<script type="module" src="page.js"></script>'}));
 try{
  await page.goto("https://folder.test/");await page.waitForFunction(()=>"folderFixture" in globalThis);
  const result=await page.evaluate(async()=>{const f=(globalThis as any).folderFixture;return {status:await f.write(),read:await f.read()};});
  expect({result,errors}).toEqual({result:{status:200,read:{status:200,bytes:[1,2,3]}},errors:[]});
  expect(await page.evaluate(()=>(globalThis as any).folderFixture.publication())).toEqual({before:["proof"],first:true,repeated:true,foreign:false,calls:1,after:[],state:"published"});
  const bytes=[0,255,128,10,13,195,40],route={write:200,error:"",read:200,bytes,contentType:"application/octet-stream",cache:"no-store",reserve:201,stage:204,hidden:204,publish:204,published:bytes,put:200,blobType:"application/octet-stream",blob:bytes};
  expect(await page.evaluate(()=>(globalThis as any).folderFixture.staticRoute())).toEqual(route);
  await page.evaluate(()=>(globalThis as any).folderFixture.close());
  const worker=await page.evaluate(()=>new Promise((resolve,reject)=>{const worker=new Worker("/worker.js",{type:"module"});worker.onmessage=event=>{resolve(event.data);worker.terminate();};worker.onerror=event=>reject(event.message);worker.postMessage(null);}));
  expect(worker).toEqual({status:200,read:{status:200,bytes:[1,2,3]},route});
  await page.reload();await page.waitForFunction(()=>"folderFixture" in globalThis);
  expect(await page.evaluate(()=>(globalThis as any).folderFixture.staticReload())).toEqual({status:200,bytes,blob:bytes});
 }finally{await context.close();await browser.close();}
},60_000);
