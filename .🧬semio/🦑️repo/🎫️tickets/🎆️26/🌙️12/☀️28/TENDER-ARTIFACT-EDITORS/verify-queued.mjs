import assert from "node:assert/strict";
import {createServer} from "node:http";
import {readFile,mkdir} from "node:fs/promises";
import {join,basename} from "node:path";
import {spawn} from "node:child_process";
const {T,ROOT}=process.env;
const root=process.env.SITE || join(ROOT,"../tender.semio-tech.com");
const memory=process.argv.includes("--memory");
const scratch=join(T,"🗑️generated");
const engine=process.argv[2];
assert.ok(["firefox","webkit"].includes(engine));
const {writeXml,writeGaebBid}=await import(process.cwd()+"/formats/xml.ts");
const {withoutPricing}=await import(process.cwd()+"/pdf-bills.ts");
const sample=JSON.parse(await readFile("🧪️tests/gaeb-alternative.json"));
const request=writeXml(withoutPricing(sample.document),"gaeb","83");
const bid=writeGaebBid(sample.document,sample.bidder);
const proposal="";
async function proof(request,proposal,engine,memory,bid){
  const wait=selector=>new Promise((resolve,reject)=>{
    const watch=new MutationObserver(check);
    const timer=setTimeout(()=>{watch.disconnect();reject(Error("Missing "+selector))},9500);
    function check(){
      const element=document.querySelector(selector);
      if(!element)return;
      watch.disconnect();
      clearTimeout(timer);
      resolve(element);
    }
    watch.observe(document.documentElement,{childList:true,attributes:true,subtree:true});
    check();
  });
  const send=async payload=>{
    if(engine==="webkit")window.webkit.messageHandlers.result.postMessage(payload);
    else await fetch("/result",{method:"POST",body:JSON.stringify(payload)});
  };
  try{
    await wait("[data-action=export]");
    (await wait("[data-action=project]")).click();
    await wait("dialog[open] input[name=title]");
    for(const name of ["First.X83","Second.X83"]){
      window.openTenderFiles({files:[{getFile:async()=>new File([request],name)},{getFile:async()=>new File([bid],"bid.x84")}]});
    }
    for(const name of ["First.X83","Second.X83"]){
      (await wait("dialog[open] [data-action=close]")).click();
      const label=await wait("dialog[open] #matchedBid");
      if(!label.textContent.includes(name))throw Error("Expected "+name+" got "+label.textContent);
    }
    await send(["passed",engine,"queued launch",navigator.userAgent]);
  }catch(e){await send(["failed",String(e),document.querySelector("dialog")?.innerText.slice(-220)])}
}
let report;
const server=createServer(async(req,res)=>{
  if(req.url.startsWith("/progress?")){console.log(decodeURIComponent(req.url));res.end("ok");return;}
  if(req.url==="/result"){
    let data="";
    for await(const part of req)data+=part;
    report=JSON.parse(data);
    res.end("OK");
    child.kill();
    return;
  }
  const file=basename(req.url.split("?")[0])||"index.html";
  const type={js:"text/javascript",css:"text/css",html:"text/html",svg:"image/svg+xml",webmanifest:"application/manifest+json",json:"application/json"}[file.split(".").at(-1)];
  if(!type)return res.writeHead(404).end();
  res.setHeader("Content-Type",type);
  if(file==="proof.js")return res.end("("+proof.toString()+")(..."+JSON.stringify([request,proposal,engine,memory,bid])+")");
  try{
    const data=await readFile(join(root,file));
    res.end(file==="index.html"?data.toString().replace("<head>",'<head><script>Object.defineProperty(window,"launchQueue",{value:{setConsumer(callback){window.openTenderFiles=callback}}})</script>')+'<script type="module" src="./proof.js"></script>':data);
  }catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const url="http://127.0.0.1:"+server.address().port+"/";
const profile=join(scratch,"profile");
await mkdir(profile,{recursive:true});
const child=engine==="webkit"?spawn("swift",[join(T,"verify-export-package.swift"),url]):spawn("/Applications/Firefox.app/Contents/MacOS/firefox",["-headless","-no-remote","-profile",profile,url]);
let output="";
child.stdout.on("data",part=>output+=part);
child.stderr.on("data",part=>process.stderr.write(part));
const timeout=setTimeout(()=>child.kill(),38000);
await new Promise(r=>child.on("exit",r));
clearTimeout(timeout);
server.close();
server.closeAllConnections();
if(engine==="webkit")report=JSON.parse(output);
console.log(report);
assert.equal(report?.[0],"passed");
