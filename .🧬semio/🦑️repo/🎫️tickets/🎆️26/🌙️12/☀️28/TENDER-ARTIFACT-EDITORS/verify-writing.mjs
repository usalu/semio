import { createServer } from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { basename, join } from "node:path";
import { spawn } from "node:child_process";

const {T, SITE}=process.env;
const firefox=process.argv[2]==="firefox";
const generated=join(T,"🗑️generated");
const profile=join(generated,"profile");

async function verify() {
  const wait=async predicate=>{
    for(let i=0;i<200;i++){
      const result=predicate();
      if(result)return result;
      await new Promise(resolve=>setTimeout(resolve,35));
    }
    throw Error("Timed out waiting for "+predicate);
  };
  const cell=()=>document.querySelector('[data-cell="1"]');
  const idle=()=>document.querySelector('#app[aria-busy="false"]');
  const state=()=>[!!idle(),window.dispatchEvent(new Event("beforeunload",{cancelable:true}))];
  const send=result=>window.webkit?.messageHandlers?.result ? window.webkit.messageHandlers.result.postMessage(result) :
    fetch("/result",{method:"POST",body:JSON.stringify(result)});
  try {
    await wait(()=>idle()&&cell());
    if(sessionStorage.getItem("reloaded")){
      if(cell().value!=="17.25")throw Error("Lost committed price or quantity");
      return send(["write passed",cell().value]);
    }
    const before=cell().value;
    const add=IDBObjectStore.prototype.add;
    const during=[];
    IDBObjectStore.prototype.add=function(...args){
      if(this.name==="events")during.push(state());
      return add.apply(this,args);
    };
    cell().value="17.25";
    cell().dispatchEvent(new Event("change",{bubbles:true}));
    await wait(()=>cell().defaultValue==="17.25"&&idle());
    document.querySelector("[data-action=undo]").click();
    await wait(()=>cell().value===before&&idle());
    document.querySelector("[data-action=redo]").click();
    await wait(()=>cell().value==="17.25"&&idle());
    IDBObjectStore.prototype.add=add;
    if(during.length!==3||during.some(row=>row.some(Boolean))||!state().every(Boolean))
      throw Error("Unexpected save state "+JSON.stringify([during,state()]));
    sessionStorage.setItem("reloaded","1");
    location.reload();
  } catch(error) {await send(["write failed",String(error)]);}
}

const server=createServer(async(req,res)=>{
  if(req.url==="/result"){
    let data="";
    for await(const part of req)data+=part;
    res.end("OK");
    console.log(data);
    process.exitCode=data.includes("write passed")?0:1;
    proc.kill();
    return;
  }
  const file=basename(req.url.split("?")[0])||"index.html";
  res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
  if(file==="proof.js")return res.end("("+verify.toString()+")()");
  try {
    const data=await readFile(join(SITE,file));
    res.end(file==="index.html"?data.toString()+'<script src="./proof.js"></script>':data);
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
  if(output.includes("write passed"))process.exitCode=0;
}
