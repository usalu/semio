import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {basename,join} from "node:path";
import {spawn} from "node:child_process";
const {T,ROOT}=process.env;
const png=(await readFile("formats/tests/onorm-media.onlv","utf8")).match(/iVBOR[A-Za-z0-9+\/=]+/)[0];
async function proof(bytes){
 const pick=s=>document.querySelector(s);
 const wait=async s=>{for(let i=0;i<100;i++){if(pick(s))return pick(s);await new Promise(r=>setTimeout(r,40))}throw Error(s)};
 const select=(s,value)=>{const el=pick(s);el.value=value;el.dispatchEvent(new Event('change',{bubbles:true}))};
 const results=[];
 try{
 for(const target of ['layout','pdf']){
 (await wait('[data-action=export]')).click();
 select('#target',target);
 pick('#supporting summary').click();select('#graphicPosition','1');
 const transfer=new DataTransfer();
 transfer.items.add(new File([Uint8Array.from(atob(bytes),c=>c.charCodeAt(0))],'detail.png',{type:'image/png'}));
 const el=pick('#supportAdd');el.files=transfer.files;el.dispatchEvent(new Event('change',{bubbles:true}));
 await wait('#graphicLinks summary');pick('#proof summary').click();
 const page=pick('#proofPage');select('#proofPage',page.max);
 await wait('#proof svg image');select('#proofZoom','200');
 results.push([target,pick('#proofMetric').textContent,page.value]);
 pick('dialog[open] [data-action=close]').click();
 }
 }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250)])}
 webkit.messageHandlers.result.postMessage(results)
}
const server=createServer(async(req,res)=>{
 const file=basename(req.url.split('?')[0])||'index.html';
 res.setHeader("Content-Type",file.endsWith(".js")?"text/javascript":file.endsWith(".css")?"text/css":"text/html");
 if(file==="proof.js")return res.end('('+proof.toString()+')("'+png+'")');
 try{let data=await readFile(join(ROOT,"../tender.semio-tech.com",file));if(file==="index.html")data=data.toString()+'<script src="./proof.js"></script>';res.end(data)}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,"127.0.0.1",r));
const proc=spawn("swift",[join(T,"verify-print-raster-webkit.swift"),"http://127.0.0.1:"+server.address().port+"/"],{stdio:['ignore','pipe','inherit']});
let output='';for await(const chunk of proc.stdout)output+=chunk;
server.close();console.log(output);if((output.match(/7 ppi/g)||[]).length!==2)process.exitCode=1;
