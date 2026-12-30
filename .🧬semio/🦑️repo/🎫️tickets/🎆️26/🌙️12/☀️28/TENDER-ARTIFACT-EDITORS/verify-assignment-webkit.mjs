import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {basename,join} from "node:path";
import {spawn} from "node:child_process";
const {T,ROOT}=process.env;
const png=(await readFile("formats/tests/onorm-media.onlv")).toString("base64");
async function proof(bytes){
 const pick=s=>document.querySelector(s);
 const wait=async s=>{for(let i=0;i<100;i++){if(pick(s))return pick(s);await new Promise(r=>setTimeout(r,40))}throw Error(s)};
 const select=(s,value)=>{const el=pick(s);el.value=value;el.dispatchEvent(new Event('change',{bubbles:true}))};
 const results=[];
 try{
 for(const target of ['layout','pdf','sia','gaeb']){
 (await wait('[data-action=export]')).click();
 select('#target',target);
 pick('#supporting summary').click();
 const transfer=new DataTransfer();
 transfer.items.add(new File([Uint8Array.from(atob(bytes),c=>c.charCodeAt(0))],'sample.onlv',{type:'application/xml'}));
 const el=pick('#supportSource');el.files=transfer.files;el.dispatchEvent(new Event('change',{bubbles:true}));
 (await wait("#graphicMatches summary")).click();
 (await wait("#matchRows [data-destination]")).click();
 select("#matchPosition","1");
 pick("#matchConfirm").click();
 pick("#matchApply").click();
 await wait("#graphicLinks summary");
 const checked=pick("#graphicLinks p").textContent;
 results.push([target,checked]);
 pick('dialog[open] [data-action=close]').click();
 }
 }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250)])}
 webkit.messageHandlers.result.postMessage(results)
}
const server=createServer(async(req,res)=>{
 const file=basename(req.url.split('?')[0])||'index.html';
 res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
 if(file==="proof.js")return res.end('('+proof.toString()+')("'+png+'")');
 try{let data=await readFile(join(process.env.SITE||join(ROOT,"../tender.semio-tech.com"),file));if(file==="index.html")data=data.toString()+'<script src="./proof.js"></script>';res.end(data)}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const proc=spawn("swift",[join(T,"verify-print-raster-webkit.swift"),"http://127.0.0.1:"+server.address().port+"/"],{stdio:['ignore','pipe','inherit']});
let output='';for await(const chunk of proc.stdout)output+=chunk;
server.close();console.log(output);if((output.match(/Fensterdetail.png/g)||[]).length!==4)process.exitCode=1;
