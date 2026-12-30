import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {basename,join,resolve} from "node:path";
import {spawn} from "node:child_process";
const {T,ROOT}=process.env;
const firefox=process.argv[2]==="firefox";
const {prepareExport}=await import(resolve("inspection.ts"));
const doc=JSON.parse(await readFile(resolve("🧪️tests/cases.json"))).document;
const samples=[];
for(const kind of ["tendering","csv","xlsx","sia","x83","onormRequest"]){
 const {data}=await prepareExport(doc,kind,false,false,undefined,false,undefined,true);
 samples.push([kind==="onormRequest"?"onlv":kind==="sia"?"crbx":kind,Buffer.from(data).toString("base64")]);
}
async function proof(samples,firefox){
 const pick=s=>document.querySelector(s);
 const wait=async s=>{for(let i=0;i<200;i++){if(pick(s))return pick(s);await new Promise(r=>setTimeout(r,40))}throw Error(s)};
 const click=async key=>(await wait('[data-action="'+key+'"]')).click();
 const results=[];
 try{
 const upload=file=>{const files=new DataTransfer();files.items.add(file);const el=pick('#file');el.files=files.files;el.dispatchEvent(new Event('change',{bubbles:true}))};
 await wait('[data-action=export]');
 for(const [extension,bytes] of samples){
 upload(new File([Uint8Array.from(atob(bytes),c=>c.charCodeAt(0))],"request."+extension));
 await click("separate");
 await wait("dialog:not([open])");
 await wait('[data-action=startpricing]');
 results.push(extension);
 await fetch('/progress?case='+extension);
 }
 let download;
 const urls=new Map(), make=URL.createObjectURL.bind(URL);
 URL.createObjectURL=blob=>{const url=make(blob);urls.set(url,blob);return url};
 HTMLAnchorElement.prototype.click=function(){download=new File([urls.get(this.href)],this.download)};
 await click('share');
 await click('sendfile');
 for(let i=0;i<150&&!download;i++)await new Promise(r=>setTimeout(r,40));
 if(!download?.name.endsWith('.tender.zip'))throw Error("archive");
 await wait("dialog:not([open])");
 await click("startpricing");
 await wait('[data-key=price]');
 upload(download);
 await click("separate");
 await wait('[data-action=startpricing]');
 if(pick('[data-key=price]'))throw Error("priced");
 await click("export");
 const target=await wait("#target");
 target.value="pdf";target.dispatchEvent(new Event("change",{bubbles:true}));
 if(!(await wait('#zeroPricing')).checked)throw Error("pdf defaults");
 results.push("invitation passed",download.size,download.name);
 }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250) || 'Closed'])}
 if(firefox)await fetch('/result',{method:'POST',body:JSON.stringify(results)});
 else webkit.messageHandlers.result.postMessage(results);
}
const server=createServer(async(req,res)=>{
 if(req.url.startsWith('/progress')){console.log(req.url);res.end('OK');return;}
 if(req.url==="/result"){
  let data="";
  for await(const part of req)data+=part;
  res.end("OK");
  console.log(data);
  process.exitCode=data.includes("invitation passed")?0:1;
  proc.kill();
  return;
 }
 const file=basename(req.url.split('?')[0])||'index.html';
 res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
 if(file==="proof.js")return res.end('('+proof.toString()+')('+JSON.stringify(samples)+','+firefox+')');
 try{let data=await readFile(join(process.env.SITE||join(ROOT,"../tender.semio-tech.com"),file));if(file==="index.html")data=data.toString()+'<script src="./proof.js"></script>';res.end(data)}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const url="http://127.0.0.1:"+server.address().port+"/";
const proc=firefox?spawn("/Applications/Firefox.app/Contents/MacOS/firefox",["-headless","-no-remote","-profile",join(T,"🗑️generated","profile"),url],{stdio:"inherit"}):spawn("swift",[join(T,"verify-export-package.swift"),url],{stdio:['ignore','pipe','inherit']});
process.exitCode=1;
const timeout=setTimeout(()=>proc.kill(),44000);
proc.on("exit",()=>{clearTimeout(timeout);server.close();server.closeAllConnections()});
if(!firefox){
 let output="";for await(const chunk of proc.stdout)output+=chunk;
 console.log(output);if(output.includes("invitation passed"))process.exitCode=0;
}
