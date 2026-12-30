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
 const upload=(name,body)=>{
  const input=pick('#file'),transfer=new DataTransfer();
  transfer.items.add(new File([body],name));
  input.files=transfer.files;
  input.dispatchEvent(new Event('change',{bubbles:true}));
 };
 await wait('[data-action=import]');
 upload("Bieter.xlsx",Uint8Array.from(atob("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"),c=>c.charCodeAt(0)));
 await wait('#tableSettings:not([hidden])');
 if(pick('#map-title').value!=='1')throw Error('wrong heading');
 select('#tableSheet','Notizen');
 await wait('#tableSettings:not([hidden])');
 if(!pick('#tableImport tbody').textContent.includes('Fußnote'))throw Error('sheet');
 upload('Wien.csv',"Export 17\r\n\r\nPos.;Kurztext;Menge;EH;EP\r\n001;\"Ma\u00df; 'A'\nmit Zubeh\u00f6r\";1,25;Stk;80,40\r\n002;'Anstrich;2;m\u00b2;5\r\n");
 await wait('#tableSettings:not([hidden])');
 if(pick('#tableStart').value!=='4'||pick('#tableDecimal').value!==',')throw Error('mapping');
 pick('#tableCurrency').value='EUR';
 pick('#tableTax').value='20';
 pick('#tableReview').click();
 await wait('#tableBack');
 const summary=pick('#importTotals').textContent;
 if(!/132[.,]60/.test(summary))throw Error(summary);
 pick('#tableBack').click();
 if(pick('#tableTax').value!=='20')throw Error('lost preferences');
 results.push("table passed",summary);
 }catch(e){results.push([String(e),pick('dialog[open]')?.innerText.slice(-250) || 'Closed'])}
 await fetch("/result",{method:"POST",body:JSON.stringify(results)})
}
const server=createServer(async(req,res)=>{
 if(req.url==="/result"){
  let data="";
  for await(const part of req)data+=part;
  res.end("OK");
  console.log(data);
  process.exitCode=data.includes("table passed")?0:1;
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
