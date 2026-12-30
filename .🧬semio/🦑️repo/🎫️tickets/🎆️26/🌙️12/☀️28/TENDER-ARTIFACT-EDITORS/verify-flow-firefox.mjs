import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {basename,join} from "node:path";
import {spawn} from "node:child_process";
const {T,ROOT}=process.env;
const png="";
async function proof(bytes){
 const pick=s=>document.querySelector(s);
 const wait=async s=>{for(let i=0;i<100;i++){if(pick(s))return pick(s);await new Promise(r=>setTimeout(r,40))}throw Error(s)};
 const select=(s,value)=>{const el=pick(s);el.value=value;el.dispatchEvent(new Event('change',{bubbles:true}))};
 const results=[];
 try{
 (await wait('[data-action=export]')).click();
 select('#target','layout');
 await wait('[data-action=download]:enabled');
 let download;
 const urls=new Map(), make=URL.createObjectURL.bind(URL);
 URL.createObjectURL=blob=>{const url=make(blob);urls.set(url,blob);return url};
 HTMLAnchorElement.prototype.click=function(){download=new File([urls.get(this.href)],this.download)};
 pick('[data-action=download]').click();
 const snapshot=JSON.parse(await download.text());
 const description=snapshot.stories.find(s=>s.id.endsWith('-description'));
 description.content='Detailed position '.repeat(400);
 const files=new DataTransfer();
 files.items.add(new File([JSON.stringify(snapshot)],'flow.layout.json'));
 const el=pick('#file');el.files=files.files;el.dispatchEvent(new Event('change',{bubbles:true}));
 const original=await wait('#retain');
 if(!original.checked)original.click();
 (await wait('[data-action=separate]')).click();
 await wait('dialog:not([open])');
 pick('[data-action=history]').click();
 (await wait('[data-action=preserve-1]')).click();
 const warning=await wait('#layoutOverflow');
 if(!warning.textContent.includes(description.id))throw Error('missing warning');
 pick('[data-action=reflow-1]').click();
 await wait('#layoutPreview svg');
 pick('#saveLayout').click();
 const fresh=JSON.parse(await download.text());
 if(fresh.pages.length<=snapshot.pages.length||fresh.stories.find(s=>s.id===description.id).content!==description.content)throw Error('rebuild');
 for(const page of fresh.pages)for(const f of page.frames)if(f.kind==='text'&&(!f.inset.w||!f.inset.h))throw Error('inset');
 results.push("reflow passed",fresh.pages.length,download.name);
 }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250) || 'Closed'])}
 await fetch("/result",{method:"POST",body:JSON.stringify(results)})
}
const server=createServer(async(req,res)=>{
 if(req.url==="/result"){
  let data="";
  for await(const part of req)data+=part;
  res.end("OK");
  console.log(data);
  process.exitCode=data.includes("reflow passed")?0:1;
  proc.kill();
  return;
 }
 const file=basename(req.url.split('?')[0])||'index.html';
 res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
 if(file==="proof.js")return res.end('('+proof.toString()+')("'+png+'")');
 try{let data=await readFile(join(process.env.SITE||join(ROOT,"../tender.semio-tech.com"),file));if(file==="index.html")data=data.toString()+'<script src="./proof.js"></script>';res.end(data)}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const proc=spawn("/Applications/Firefox.app/Contents/MacOS/firefox",["-headless","-no-remote","-profile",join(T,"🗑️generated","profile"),"http://127.0.0.1:"+server.address().port+"/"],{stdio:"inherit"});
process.exitCode=1;
const timeout=setTimeout(()=>proc.kill(),23000);
proc.on("exit",()=>{clearTimeout(timeout);server.close();server.closeAllConnections()});
