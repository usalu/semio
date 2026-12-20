const {spawn,execFileSync}=require("node:child_process"), fs=require("node:fs"),path=require("node:path"), assert=require("node:assert/strict");
const Ajv=require("ajv");
const out=path.join(__dirname,"🗑️generated"), exe=process.argv[2]||path.join(out,"target/debug/console-check");
const cases=require(path.resolve(process.argv[3],"cases.json"));
const contract=JSON.parse(execFileSync(exe,["cli","contract"]));
const validate=new Ajv({strict:false}).compile(contract);
for (const v of cases.valid) assert(validate(v),JSON.stringify(validate.errors));
for (const v of cases.invalid) assert(!validate(v));
const children=[], token="integration-test-only-0000000000", wait=ms=>new Promise(r=>setTimeout(r,ms));
async function start(id,config){
 const data=fs.mkdtempSync(path.join(out,id));
 if(process.platform!=="win32")fs.writeFileSync(path.join(data,"repo"),'#!/bin/sh\nif [ "$1" = cache ]; then printf "%s" "$*" > "' + data + '/cache-result"; else exit 1; fi\n',{mode:0o700});
 const file=path.join(data,"config.json");
 fs.writeFileSync(file,JSON.stringify({id,fleet:false,...config}));
 const env={...process.env,PATH:data+path.delimiter+process.env.PATH,SEMIO_DASHBOARD_CONFIG:file,SEMIO_DASHBOARD_DATA:data,SEMIO_DASHBOARD_TOKEN:token};
 const p=spawn(exe,["web","127.0.0.1:0"],{env});children.push(p);
 const url=await new Promise((resolve,reject)=>{let log="";p.stderr.on("data",b=>{log+=b.toString();let m=log.match(/http:\/\/127\.0\.0\.1:\d+(?= )/);if(m)resolve(m[0])});p.once("exit",reject)});
 return {url,token,env:{...env,SEMIO_DASHBOARD_URL:url}};
}
async function run(){
 const disposable=spawn(process.execPath,["-e","setTimeout(()=>{},60000)"]);children.push(disposable);
 const viewer="read-only-integration-test-credential";
 const worker=await start("b",{clients:{fake:{argv:[process.execPath,"-e","process.exit(0)"]}},projects:{docs:{argv:[process.execPath,"-e","require('http').createServer((req,res)=>res.end('ready')).listen(19847,'127.0.0.1')"],url:"http://127.0.0.1:19847"}}});
 const hub=await start("a",{projects:{},users:{view:{token:viewer,role:"viewer"}},peers:{b:{url:worker.url,token},offline:{url:"http://127.0.0.1:1",token}}});
 const headers={Authorization:"Bearer "+token,"Content-Type":"application/json"};
 const query=async (suffix="")=>(await fetch(hub.url+"/api/state"+suffix,{headers})).json();
 const act=async (v,status=200)=>{const r=await fetch(hub.url+"/api/action",{method:"POST",headers,body:JSON.stringify({node:"b",...v})});const answer=await r.json();assert.equal(r.status,status,JSON.stringify(answer));return answer};
 assert.equal((await fetch(hub.url+"/api/state")).status,401);
 const readonly={...headers,Authorization:"Bearer "+viewer};
 assert.equal((await fetch(hub.url+"/api/state",{headers:readonly})).status,200);
 assert.equal((await fetch(hub.url+"/api/action",{method:"POST",headers:readonly,body:JSON.stringify({node:"b",action:"clear"})})).status,403);
 let state;
 for(let i=0;i<60;i++){state=await query();if(state.samples.length>=2)break;await wait(250);}
 assert(validate(state),JSON.stringify(validate.errors));
 assert.equal(state.nodes.length,3);assert(state.nodes.find(n=>n.id==="offline").error);
 const b=state.nodes.find(n=>n.id==="b");assert(b.os&&b.programs.length&&b.processes.length);
 const old=await query("?at="+b.at);assert.equal(old.nodes.find(n=>n.id==="b").os,b.os);
 assert((await query("?at=0")).nodes.every(n=>n.error));
 assert(b.processes.some(p=>p.pid===disposable.pid));
 await act({action:"kill",pid:disposable.pid});
 if(process.platform!=="win32"){
   await act({action:"clear"});
   await wait(200);
   assert.equal(fs.readFileSync(path.join(worker.env.SEMIO_DASHBOARD_DATA,"cache-result"),"utf8"),"cache gc --area=nx-tooling,nx-tmp");
 }
 await act({action:"dev",project:"unknown"},400);
 await act({action:"kill",pid:1},400);
 await act({action:"prompt",client:"fake",prompt:"-x"},400);
 await act({action:"prompt",client:"fake",prompt:"controlled input"});
 assert(disposable.signalCode||disposable.exitCode!==null);
 const dev=await act({action:"dev",project:"docs"});
 try{
  await act({action:"dev",project:"docs"},400);
  const a=JSON.parse(execFileSync(exe,["cli","state"],{env:hub.env}));
  assert(a.events.some(e=>e.node==="b"&&e.kind==="prompt"&&e.detail.includes("controlled input")));
  const server=a.servers.find(s=>s.node==="b"&&s.pid===dev.pid);assert(server);
  await wait(300);assert.equal(await (await fetch(server.url)).text(),"ready");
 }finally{await act({action:"stop",pid:dev.pid})}
 assert.equal((await query()).servers.length,0);
 console.log("PASS schema, authentication, viewer scope, process termination, cache command, 2 nodes, outage, history, prompt, dev page, stop, CLI");
}
run().catch(e=>{console.error(e);process.exitCode=1}).finally(()=>children.forEach(p=>p.kill()));
