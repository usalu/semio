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
 select('#target','gaeb');
 (await wait('#exportPackage summary')).click();
 if(!pick('#exportPackage button').disabled)throw Error('missing consent');
 pick('#exportPackage input').click();
 let download;
 const urls=new Map(), make=URL.createObjectURL.bind(URL);
 URL.createObjectURL=blob=>{const url=make(blob);urls.set(url,blob);return url};
 HTMLAnchorElement.prototype.click=function(){download=new File([urls.get(this.href)],this.download)};
 pick('#exportPackage button').click();
 await wait('#exportPackage button:enabled');
 for(let i=0;i<100&&!download;i++)await new Promise(r=>setTimeout(r,40));
 results.push(download.name,download.size);
 pick('#zeroPricing').click();
 await wait('#reopened');
 if(pick('#exportPackage'))throw Error('privacy');
 pick('dialog[open] [data-action=close]').click();
 const files=new DataTransfer();
 files.items.add(download);
 const el=pick('#file');el.files=files.files;el.dispatchEvent(new Event('change',{bubbles:true}));
 await wait('#portableContents button');
 results.push(pick('#portableContents').textContent);
 }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250) || 'Closed'])}
 webkit.messageHandlers.result.postMessage(results)
}
const server=createServer(async(req,res)=>{
 console.log(req.url);const file=basename(req.url.split('?')[0])||'index.html';
 res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
 if(file==="proof.js")return res.end('('+proof.toString()+')("'+png+'")');
 try{let data=await readFile(join(process.env.SITE||join(ROOT,"../tender.semio-tech.com"),file));if(file==="index.html")data=data.toString()+'<script src="./proof.js"></script>';res.end(data)}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const proc=spawn("swift",[join(T,"verify-export-package.swift"),"http://127.0.0.1:"+server.address().port+"/"],{stdio:['ignore','pipe','inherit']});
let output='';for await(const chunk of proc.stdout)output+=chunk;
server.close();console.log(output);if(!output.includes('Export.x82')||!output.includes('.txt')||!output.includes('.tender.zip'))process.exitCode=1;
