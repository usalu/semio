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
const request=await readFile(join(scratch,"reference.x83"),"utf8");
const proposal=await readFile(join(scratch,"proposal.x85"),"utf8");
const bid=await readFile(join(scratch,"bid.x84"),"utf8");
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
    if(memory) {
      const check=(step,expected)=>{
        const guarded=!window.dispatchEvent(new Event("beforeunload",{cancelable:true}));
        if(guarded!==expected)throw Error(step+" "+guarded);
      };
      check("initial",false);
      (await wait("[data-action=project]")).click();
      (await wait("dialog input[name=title]")).value="Storage disabled";
      (await wait("dialog [type=submit]")).click();
      await wait("dialog:not([open])");
      if(!document.title.includes("Storage disabled"))throw Error(document.title);
      check("edited",true);
      for(const [cmd,expected] of [["undo",false],["redo",true],["undo",false]]){
        (await wait("[data-action="+cmd+"]:enabled")).click();
        await new Promise(resolve=>setTimeout(resolve,80));
        check(cmd,expected);
      }
      return send(["passed",engine,"memory"]);
    }
    const input=await wait("#file");
    const a=new File([request],"Town.X83",{type:"application/xml"});
    const b=new File([proposal],"Alpine.x85",{type:"application/xml"});
    const xml=new File([proposal],"Alpine.XML",{type:"application/xml"});
    const generic=new File([request],"Town.gaeb",{type:"application/xml"});
    for(const files of [[a,b],[b,a],[xml,generic],[generic,xml],[a,xml],[generic,b],[b,b]]){
      await fetch('/progress?'+encodeURIComponent(files.map(file=>file.name).join(' ')));
      const transfer=new DataTransfer();
      for(const file of files)transfer.items.add(file);
      input.files=transfer.files;
      input.dispatchEvent(new Event("change",{bubbles:true}));
      if(files[0]===files[1])await wait("dialog[open] #selectionError");
      else {
        const info=await wait("dialog[open] #alternativeDetails");
        if(!info.textContent.includes("Alpine"))throw Error("Bidder");
        const filter=await wait("#referenceChanges select");
        filter.value="Modified";
        filter.dispatchEvent(new Event("change"));
        if(document.querySelectorAll("#referenceChanges li").length!==1)throw Error("Modified position");
      }
      (await wait("dialog [data-action=close]")).click();
      await wait("dialog:not([open])");
      await new Promise(resolve=>setTimeout(resolve,50));
    }
    const x84=new File([bid],"Alpine.X84",{type:"application/xml"});
    const genericBid=new File([bid],"Alpine.GAEB",{type:"application/xml"});
    for(const files of [[x84,a],[a,x84],[genericBid,generic]]){
      await fetch('/progress?'+encodeURIComponent(files.map(file=>file.name).join(' ')));
      const transfer=new DataTransfer();
      files.forEach(file=>transfer.items.add(file));
      input.files=transfer.files;
      input.dispatchEvent(new Event("change",{bubbles:true}));
      const label=await wait("#matchedBid");
      if(!label.textContent.includes("Alpine")||!label.textContent.includes(files[0].name)||!label.textContent.includes(files[1].name))throw Error("X84 selection");
      if(document.querySelector("#retainFiles")?.checked)throw Error("Unexpected retention");
      (await wait("dialog [data-action=close]")).click();
      await wait("dialog:not([open])");
      await new Promise(resolve=>setTimeout(resolve,50));
    }
    await send(["passed",engine,"X83 with X84 and X85",navigator.userAgent]);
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
    res.end(file==="index.html"?data.toString().replace("<head>",memory?'<head><script>Object.defineProperty(window,"indexedDB",{value:{open(){throw new DOMException("Test","SecurityError")}}})</script>':"<head>")+'<script type="module" src="./proof.js"></script>':data);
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
