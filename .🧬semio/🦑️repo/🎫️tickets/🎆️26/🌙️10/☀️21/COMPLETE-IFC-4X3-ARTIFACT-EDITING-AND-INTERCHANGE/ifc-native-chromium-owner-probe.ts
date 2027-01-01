import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
const quiet=resolve(import.meta.dirname,"🗑️generated","native-chromium-owner-probe");
await mkdir(quiet,{recursive:true});
const owner=resolve(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser");
const {browserLaunchOptionsV1,launchBrowserV1}=await import(owner+"/🟦️.ts");
const {ensureRepositoryBrowserPathV1}=await import(owner+"/🧰️preparation/🟦️.ts");
ensureRepositoryBrowserPathV1(process.cwd(),process.env);
const site=Bun.serve({hostname:"127.0.0.1",port:0,fetch(req) {
 const path=new URL(req.url).pathname;
 if(path==="/worker.js")return new Response('postMessage({suspending:typeof WebAssembly.Suspending==="function",promising:typeof WebAssembly.promising==="function"})',{headers:{"Content-Type":"text/javascript"}});
 return new Response('<input aria-label="IFC file" type="file"><button id="export">Export IFC</button><canvas></canvas><script>document.getElementById("export").onclick=()=>{const file=document.querySelector("input").files[0];const a=document.createElement("a");a.href=URL.createObjectURL(file);a.download=file.name;a.click();};</script>',{headers:{"Content-Type":"text/html"}});
}});
let browser: Awaited<ReturnType<typeof launchBrowserV1>> | undefined;
try{
 browser=await launchBrowserV1({...browserLaunchOptionsV1(),timeout:30_000,env:{...process.env,TMPDIR:quiet,TMP:quiet,TEMP:quiet}});
 const page=await browser.newPage({acceptDownloads:true});
 await page.goto(site.url.href);
 const file=Buffer.from("ISO-10303-21;\nEND-ISO-10303-21;\n");
 const input=page.getByLabel("IFC file");
 const chooser=page.waitForEvent("filechooser");
 await input.click();
 await (await chooser).setFiles({name:"owner-probe.ifc",mimeType:"application/x-ifc",buffer:file});
 const outgoing=page.waitForEvent("download");
 await page.getByRole("button",{name:"Export IFC"}).click();
 const download=await outgoing,stream=await download.createReadStream(),parts:Buffer[]=[];
 for await(const part of stream)parts.push(Buffer.from(part));
 const matches=Buffer.concat(parts).equals(file)&&download.suggestedFilename()==="owner-probe.ifc";
 const capabilities=await page.evaluate(async()=>{
  const canvas=document.querySelector("canvas")!,webgl2=canvas.getContext("webgl2")!==null;
  const worker=new Worker("/worker.js",{type:"module"});
  const jspi=await new Promise<{suspending:boolean;promising:boolean}>((resolve,reject)=>{
   const deadline=setTimeout(()=>reject(Error("Module worker timed out")),5000);
   worker.onmessage=event=>{clearTimeout(deadline);resolve(event.data);};
   worker.onerror=event=>{clearTimeout(deadline);reject(Error(event.message));};
  }).finally(()=>worker.terminate());
  return {webgl2,...jspi};
 });
 console.log(JSON.stringify({version:browser.version(),fileChooser:true,download:matches,...capabilities}));
 if(!matches||!capabilities.webgl2||!capabilities.suspending||!capabilities.promising)process.exitCode=1;
}finally{await browser?.close();site.stop(true);}
