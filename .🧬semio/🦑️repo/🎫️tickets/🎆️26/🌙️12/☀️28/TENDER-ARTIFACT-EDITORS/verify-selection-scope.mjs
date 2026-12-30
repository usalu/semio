import { createServer } from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { basename, join } from "node:path";
import { spawn } from "node:child_process";

const {T, SITE}=process.env;
const firefox=process.argv[2]==="firefox";
const generated=join(T,"🗑️generated");
const profile=join(generated,"selection-profile");
const xml=await readFile("formats/tests/gaeb-media.x83","utf8");

async function verify() {
  const wait=async predicate=>{
    for(let i=0;i<200;i++){
      const result=predicate();
      if(result)return result;
      await new Promise(resolve=>setTimeout(resolve,35));
    }
    throw Error("Timed out waiting for "+predicate);
  };
  const send=result=>window.webkit?.messageHandlers?.result ? window.webkit.messageHandlers.result.postMessage(result) :
    fetch("/result",{method:"POST",body:JSON.stringify(result)});
  try {
    const frame=document.createElement("iframe");
    document.body.append(frame);
    const open=async key=>{
      frame.src="/tender/?editor="+key;
      await wait(()=>frame.contentDocument?.querySelector("#format")?.value===key);
    };
    await open("tendering");
    if(!navigator.serviceWorker)throw Error("Service workers unavailable");
    await wait(()=>frame.contentWindow.navigator.serviceWorker.controller);
    const registration=await navigator.serviceWorker.getRegistration("/tender/");
    if(registration.scope!==location.origin+"/tender/")throw Error("Incorrect service worker scope");
    await fetch("/offline",{method:"POST"});
    for (const key of ["gaeb","onorm","sia","tendering"])await open(key);
    const q=s=>frame.contentDocument.querySelector(s);
    const input=q("#file");
    const data=new frame.contentWindow.DataTransfer();
    data.items.add(new frame.contentWindow.File([TEST_XML],"glazing.x83",{type:"application/xml"}));
    input.files=data.files;
    input.dispatchEvent(new frame.contentWindow.Event("change"));
    await wait(()=>q("#reviewImportFiles"));
    q("#reviewImportFiles").click();
    await wait(()=>q("#importFileRows input"));
    if(q("#importFileRows input:checked")||q("#retain").checked)throw Error("unexpected default selection");
    q("#importFileRows input").click();
    q('[data-action="separate"]').click();
    await wait(()=>!q("dialog[open]"));
    await open("gaeb");
    q('[data-action="export"]').click();
    await wait(()=>q("#reviewSet"));
    q("#supporting details").open=true;
    await wait(()=>q("#savedSet option"));
    q("#reviewSet").click();
    await wait(()=>q("#setRows label"));
    if(frame.contentDocument.querySelectorAll("#setRows label").length!==1)throw Error("file count");
    await send(["scope passed",q("#setRows").textContent,navigator.userAgent]);
  }catch(error){await send(["scope failed",String(error)]);}
}
let offline=false;
const server=createServer(async(req,res)=>{
  console.log(req.url);
  if(req.url==="/result"){
    let data="";
    for await(const part of req)data+=part;
    res.end("OK");
    console.log(data);
    process.exitCode=data.includes("scope passed")?0:1;
    proc.kill();
    return;
  }
  if(req.url==="/")return res.writeHead(200,{"Content-Type":"text/html"}).end('<!doctype html><body><script src="/proof.js"></script>');
  if(req.url==="/offline"){offline=true;return res.end("OK");}
  if(offline)return res.writeHead(503).end();
  const path=req.url.split("?")[0];
  const file=path==="/tender/"?"index.html":basename(path);
  res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
  if(file==="proof.js")return res.end("("+verify.toString().replace("TEST_XML",()=>JSON.stringify(xml))+")()");
  try {
    const data=await readFile(join(SITE,file));
    res.end(data);
  }catch{res.writeHead(404).end();}
});
await mkdir(profile,{recursive:true});
await new Promise(resolve=>server.listen(0,"127.0.0.1",resolve));
const url="http://127.0.0.1:"+server.address().port+"/";
process.exitCode=1;
const proc=firefox?spawn("/Applications/Firefox.app/Contents/MacOS/firefox",["-headless","-no-remote","-profile",profile,url],{stdio:"inherit"}):
  spawn("swift",[join(T,"verify-export-package.swift"),url],{stdio:["ignore","pipe","inherit"]});
const timeout=setTimeout(()=>proc.kill(),45000);
proc.on("exit",()=>{clearTimeout(timeout);server.close();server.closeAllConnections()});
if(!firefox){
  let output="";
  for await(const chunk of proc.stdout)output+=chunk;
  console.log(output);
  if(output.includes("scope passed"))process.exitCode=0;
}

