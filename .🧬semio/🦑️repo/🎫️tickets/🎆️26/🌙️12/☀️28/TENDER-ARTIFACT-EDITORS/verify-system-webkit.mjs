/** 🧭 Exports the open project in every format, imports each file again in the system WebKit and exports the next format from that copy. The unpriced formats and E1S, which renumbers free codes, change the bill by design and come last. SITE is the built folder. */
import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {basename,dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {spawn} from "node:child_process";
async function proof(){
 const pick=s=>document.querySelector(s), results=[], errors=[];
 addEventListener("error",e=>errors.push(e.message)); addEventListener("unhandledrejection",e=>errors.push(String(e.reason)));
 const wait=async(s,n=200)=>{for(let i=0;i<n;i++){const el=pick(s);if(el)return el;await new Promise(r=>setTimeout(r,40))}throw Error("missing "+s)};
 const urls=new Map(), make=URL.createObjectURL.bind(URL); let download;
 URL.createObjectURL=blob=>{const url=make(blob);urls.set(url,blob);return url};
 HTMLAnchorElement.prototype.click=function(){download=new File([urls.get(this.href)],this.download)};
 const note=row=>{results.push(row);fetch("./row?"+encodeURIComponent(row.join(" | "))).catch(()=>{})};
 const last=["x83","onormRequest","e1s"];
 const bill=()=>[document.querySelectorAll(".positions tbody tr").length+" rows",...document.querySelector(".summary")?.innerText.split(/\n+/)??["no summary"]].join(" ");
 try{
  (await wait("[data-action=export]")).click();
  const targets=[...(await wait("#target")).options].map(o=>o.value).filter(Boolean).sort((a,b)=>last.indexOf(a)-last.indexOf(b));
  pick("dialog[open]").close();
  await wait(".summary"); const start=bill(); note(["start",start,targets.length]);
  for(const target of targets){
   try{
    download=undefined;
    (await wait("[data-action=export]")).click();
    const select=await wait("#target"); select.value=target; select.dispatchEvent(new Event("change",{bubbles:true}));
    (await wait("[data-action=download]:enabled")).click();
    for(let i=0;i<200&&!download;i++)await new Promise(r=>setTimeout(r,40));
    if(!download)throw Error("no download: "+pick("dialog[open]")?.innerText.slice(-200));
    if(pick("dialog[open]"))pick("dialog[open]").close();
    const files=new DataTransfer(); files.items.add(download);
    const input=pick("#file"); input.files=files.files; input.dispatchEvent(new Event("change",{bubbles:true}));
    (await wait("[data-action=separate]:enabled")).click();
    await wait("body:not(:has(dialog[open]))");
    await new Promise(r=>setTimeout(r,150));
    const now=bill(), changes=last.includes(target);
    note([target,download.name,download.size,now,...(!changes&&now!==start?["FAILED totals differ"]:[])]);
   }catch(e){note([target,"FAILED",String(e),pick("dialog[open]")?.innerText.slice(0,300)??""]);pick("dialog[open]")?.close()}
   await new Promise(r=>setTimeout(r,60));
   const project=pick("#project"); if(project&&project.options?.length>1){project.selectedIndex=0;project.dispatchEvent(new Event("change",{bubbles:true}));await new Promise(r=>setTimeout(r,200))}
  }
 }catch(e){note(["FAILED",String(e)])}
 note(["errors",...errors]);
 webkit.messageHandlers.result.postMessage(results);
}
const types={js:"text/javascript",css:"text/css",html:"text/html",json:"application/json",svg:"image/svg+xml",webmanifest:"application/manifest+json",txt:"text/plain"};
const server=createServer(async(req,res)=>{
 const file=basename(req.url.split("?")[0])||"index.html";
 res.setHeader("Content-Type",types[file.split(".").at(-1)]??"application/octet-stream");
 if(file==="row"){console.log(decodeURIComponent(req.url.split("?")[1]));return res.end()}
 if(file==="proof.js")return res.end("("+proof.toString()+")()");
 try{let data=await readFile(join(process.env.SITE,file));if(file==="index.html")data=data.toString()+'<script src="./proof.js"></script>';res.end(data)}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const run=spawn("swift",[join(dirname(fileURLToPath(import.meta.url)),"verify-system-webkit.swift"),"http://127.0.0.1:"+server.address().port+"/"],{stdio:["ignore","pipe","inherit"]});
let output="";for await(const chunk of run.stdout)output+=chunk;
server.close();
let rows;try{rows=JSON.parse(output)}catch{console.log(output);process.exit(1)}
if(rows.some(row=>row.some(cell=>String(cell).startsWith("FAILED")))||rows.at(-1).length>1)process.exitCode=1;
