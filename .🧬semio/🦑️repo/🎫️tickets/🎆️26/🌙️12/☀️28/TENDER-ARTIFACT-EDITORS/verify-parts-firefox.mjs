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
 const bill={"title": "Haus & Hof", "number": "001", "client": "M\u00fcller, AG", "currency": "CHF", "date": "2026-04-04", "tax": 8.1, "items": [{"kind": "section", "id": "a", "code": "01", "title": "Bau", "unit": "", "quantity": 0, "price": 0, "description": ""}, {"kind": "item", "id": "b", "code": "01.01", "title": "Stein", "unit": "m\u00b2", "quantity": 1.5, "price": 2.67, "description": "A \"line\"\nB"}, {"kind": "item", "id": "c", "code": "01.02", "title": "Holz", "unit": "m", "quantity": 2, "price": 10, "description": ""}]};bill.items[2].tax=2.6;
 upload('#file',new File([JSON.stringify(bill)],'request.tendering'));
 const original=await wait('#retain');if(!original.checked)original.click();
 (await wait('[data-action=separate]')).click();
 await wait('dialog:not([open])');
 pick('[data-action=export]').click();
 select('#target','siaSet');
 let download;
 const urls=new Map(), make=URL.createObjectURL.bind(URL);
 URL.createObjectURL=blob=>{const url=make(blob);urls.set(url,blob);return url};
 HTMLAnchorElement.prototype.click=function(){download=new File([urls.get(this.href)],this.download)};
 (await wait('#zeroPricing')).click();
 (await wait('#keepRates')).click();
 (await wait('[data-action=recordissue]')).click();
 (await wait('[name=issueTitle]')).value='Brig';
 pick('form button[type=submit]').click();
 for(let i=0;i<100&&!download;i++)await new Promise(r=>setTimeout(r,50));
 if(!download?.name.endsWith('.sia.zip'))throw Error('invitation');
 await wait('dialog:not([open])');
 const invitation=download;
 download=undefined;
 pick('[data-action=export]').click();
 select('#target','siaSet');
 (await wait('[data-action=bid]:enabled')).click();
 if((await wait('[name=bidFormat]')).value!=='sia.zip')throw Error('format');
 pick('form button[type=submit]').click();
 for(let i=0;i<100&&!download;i++)await new Promise(r=>setTimeout(r,50));
 if(!download?.name.endsWith('.sia.zip')||download.size<100)throw Error('offer');
 await wait('dialog:not([open])');
 pick('[data-action=tab-bids]').click();
 (await wait('[data-action=issues]')).click();
 (await wait('[data-action=useissue-0]')).click();
 await wait('#issueContext');
 if(!pick('#offers').accept.includes('.bid.zip'))throw Error('picker');
 const source=await download.arrayBuffer();
 const view=new DataView(source);
 const entries={};
 for(let at=0;view.getUint32(at,true)===0x04034b50;){
   const size=view.getUint32(at+18,true),len=view.getUint16(at+26,true),start=at+30+len+view.getUint16(at+28,true);
   const name=new TextDecoder().decode(new Uint8Array(source,at+30,len));
   if(view.getUint16(at+8,true)!==0)throw Error('compression');
   entries[name]=source.slice(start,start+size);
   at=start+size;
 }
 pick('[data-action=collectbids]').click();
 (await wait('[name=bidder]')).value='Brig';
 for(const rate of ['2.6','8.1']){
    const part=entries['vat-'+rate+'0.crbx'];
    if(!part)throw Error('part');
    upload('input[data-rate="'+rate+'"]',new File([part],'Glas.crbx'));
 }
 pick('form button[type=submit]').click();
 (await wait('[data-action=replyfiles-0]')).click();
 const files=await wait('#replyFiles');
 if(files.querySelectorAll('button').length!==2)throw Error('replies');
 download=undefined;
 files.querySelector('button').click();
 if(download?.name!=='Glas.crbx'||download.size!==entries['vat-2.60.crbx'].byteLength)throw Error('original');
 pick('dialog [data-action=close]').click();
 await wait('dialog:not([open])');
 (await wait('[data-action=choose-0]')).click();
 await wait('#bidchanges');
 if(!pick('#heading').innerText.includes('451'))throw Error('review');
 results.push("parts passed",invitation.size,download.size,download.name);
  }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250) || 'Closed'])}
 await fetch("/result",{method:"POST",body:JSON.stringify(results)})
}
const server=createServer(async(req,res)=>{
 if(req.url==="/result"){
  let data="";
  for await(const part of req)data+=part;
  res.end("OK");
  console.log(data);
  process.exitCode=data.includes("parts passed")?0:1;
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
