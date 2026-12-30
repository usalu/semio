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
 const upload=(selector,file)=>{const files=new DataTransfer();files.items.add(file);const el=pick(selector);el.files=files.files;el.dispatchEvent(new Event('change',{bubbles:true}))};
 await wait('[data-action=export]');
 upload('#file',new File([JSON.stringify({"title": "Haus & Hof", "number": "001", "client": "M\u00fcller, AG", "currency": "CHF", "date": "2026-04-04", "tax": 8.1, "items": [{"kind": "section", "id": "a", "code": "01", "title": "Bau", "unit": "", "quantity": 0, "price": 0, "description": ""}, {"kind": "item", "id": "b", "code": "01.01", "title": "Stein", "unit": "m\u00b2", "quantity": 1.5, "price": 2.67, "description": "A \"line\"\nB"}, {"kind": "item", "id": "c", "code": "01.02", "title": "Holz", "unit": "m", "quantity": 2, "price": 10, "description": ""}]})],'request.tendering'));
 const original=await wait('#retain');if(!original.checked)original.click();
 (await wait('[data-action=separate]')).click();
 await wait('dialog:not([open])');
 pick('[data-action=export]').click();
 (await wait('[data-action=order]')).click();
 let download;
 const urls=new Map(), make=URL.createObjectURL.bind(URL);
 URL.createObjectURL=blob=>{const url=make(blob);urls.set(url,blob);return url};
 HTMLAnchorElement.prototype.click=function(){download=new File([urls.get(this.href)],this.download)};
 const order={"owner": {"name": "M\u00fcller, AG", "street": "Marktgasse 1", "postalCode": "3011", "city": "Bern"}, "contractor": {"name": "Roth & S\u00f6hne", "street": "Talweg 7", "postalCode": "8001", "city": "Z\u00fcrich"}, "number": "ZH-26/154", "date": "2026-04-22"};
 const field=name=>pick('dialog [name="'+name+'"]');
 for(const [key,value] of Object.entries(order)){
   if(typeof value==='string')field(key).value=value;
   else for(const [label,text] of Object.entries(value))if(key!=='owner'||label!=='name')field(key+'.'+label).value=text;
 }
 field('number').dispatchEvent(new Event('input',{bubbles:true}));
 pick('[data-action=generate-order]').click();
 (await wait('[data-action=download-order]:not([hidden])')).click();
 const xml=await download.text();
 if(!download.name.endsWith('.x86')||!xml.includes('<DP>86</DP>'))throw Error('order');
 pick('[data-action=standard-order]').click();
 (await wait('#orderReadback summary')).click();
 pick('[data-action=plain-order]').click();
 if(!download.name.endsWith('.standard.x86')||(await download.text()).includes('semio-tender-v2:'))throw Error('standard');
 const copies=[];
 for(const format of ["pdf","layout"]){
   pick("[data-action="+format+"-order]").click();
   await wait("[data-action=publication-order]:not([hidden])");
   if(!pick("#proof .sheet").textContent.includes(order.number))throw Error(format+" proof");
   pick("[data-action=publication-order]").click();
   copies.push(download);
 }
 pick('[data-action=package-order]').click();
 await wait('[data-action=package-order]:not(:disabled)');
 if(!download.name.endsWith('.tender.zip'))throw Error('package');
 pick('dialog [data-action=close]').click();
 await wait('dialog:not([open])');
 const project=download;
 for(const copy of copies){
   upload('#file',copy);
   (await wait("[data-action=enclosedorder]")).click();
   if((await download.text())!==xml)throw Error(copy.name+" enclosed xml");
   results.push(copy.name,copy.size);
   pick('dialog [data-action=close]').click();
   await wait('dialog:not([open])');
 }
 download=project;
 upload('#file',download);
 (await wait('[data-action=editorder]')).click();
 if(field('contractor.city').value!==order.contractor.city||field('number').value!==order.number)throw Error('reopen');
 results.push("order passed",download.size,download.name);
  }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250) || 'Closed'])}
 await fetch("/result",{method:"POST",body:JSON.stringify(results)})
}
const server=createServer(async(req,res)=>{
 if(req.url==="/result"){
  let data="";
  for await(const part of req)data+=part;
  res.end("OK");
  console.log(data);
  process.exitCode=data.includes("order passed")?0:1;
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
