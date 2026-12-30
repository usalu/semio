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
const request = JSON.parse(await readFile("🧪️tests/print-range.json"));
const proposal="", bid="";
async function proof(request,proposal,engine,memory,bid){
  const wait=selector=>new Promise((resolve,reject)=>{
    fetch("/progress?"+encodeURIComponent(selector));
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
    const fixture=request;
    const items=Array.from({length:fixture.rows},(_,index)=>{
      const code=String(index+1).padStart(4,"0");
      return {...fixture.position,code,id:"row-"+code,title:fixture.position.title+" "+code};
    });
    const data=new DataTransfer();
    data.items.add(new File([JSON.stringify({...fixture.project,items})],"bill.tendering"));
    const input=await wait("#file");
    input.files=data.files;
    input.dispatchEvent(new Event("change",{bubbles:true}));
    (await wait("dialog[open] [data-action=separate]")).click();
    await wait("dialog:not([open])");
    await fetch("/progress?committed");
    (await wait("[data-action=tab-page]")).click();
    (await wait("#previewRow")).value="152";
    (await wait("[data-action=previewGo]")).click();
    const selected=await wait('.paper .line[tabindex="-1"]');
    if(!selected.textContent.includes("Element 0152") || document.activeElement!==selected)throw Error("Focus target "+document.activeElement?.tagName+" "+selected.textContent);
    for(const priced of [true,false]){
      if(!priced){
        const format=await wait("#format");
        format.value="x83";
        format.dispatchEvent(new Event("change",{bubbles:true}));
        (await wait("[data-action=tab-page]")).click();
      }
      window.dispatchEvent(new Event("beforeprint"));
      const rows=Array.from(document.querySelectorAll("#billPrint .line"));
      if(rows.length!==fixture.rows || !rows.every((row,index)=>row.textContent.includes(items[index].title)&&row.textContent.includes("×")===priced))throw Error("Printed rows");
      window.dispatchEvent(new Event("afterprint"));
      if(document.querySelector("#billPrint")||document.querySelectorAll(".paper .line").length!==fixture.screenRows)throw Error("Cleanup");
    }
    await send(["passed",engine,"full print and price suppression",navigator.userAgent]);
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
    res.end(file==="index.html"?data.toString()+'<script type="module" src="./proof.js"></script>':data);
  }catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const url="http://127.0.0.1:"+server.address().port+"/";
const profile=join(scratch,"print-profile");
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
if(engine==="webkit" && output.trim())report=JSON.parse(output);
console.log(report);
assert.equal(report?.[0],"passed");
