const fs=require("node:fs"),http=require("node:http"),net=require("node:net"),path=require("node:path"),{spawn}=require("node:child_process"),{createHash,randomBytes}=require("node:crypto");
const ticket=__dirname, generated=path.join(ticket,"🗑️generated"), staticAssignments=process.argv.includes("--static-assignments"), clipRouting=process.argv.includes("--clip-routing"), realAssignments=staticAssignments||clipRouting||process.argv.includes("--real-assignments");
let root=ticket;
while(!fs.existsSync(path.join(root,"🎓️teaching"))){
  const parent=path.dirname(root);
  if(parent===root)throw Error("Repository root not found");
  root=parent;
}
const out=path.join(generated,staticAssignments?"course-static-real-pdfs":clipRouting?"course-browser-clips":realAssignments?"course-browser-real-pdfs":"course-browser-fallback"), course=path.join(root,"🎓️teaching/🏛️architecture/📚️course"), bundle=path.join(course,"📦️packages/🟦️typescript"), exe=process.env.COURSE_BROWSER_PROCTOR??path.join(root,".cache/b/r/m/u/l/pfe60b9/t-ce555540/prototype/proctor");
const sha256=bytes=>createHash("sha256").update(bytes).digest("hex");
const inputs=require("./course-pdf-digests.json");
fs.mkdirSync(out,{recursive:true});
const children=[];
let cache;
process.on("exit",()=>{if(cache)fs.rmSync(cache,{recursive:true,force:true,maxRetries:3})});
function child(cmd,args,opts={}){const p=spawn(cmd,args,{cwd:root,env:process.env,stdio:"inherit",...opts}); children.push(p);return p}
function childStatus(p){return new Promise((ok,no)=>{p.once("error",no);p.once("exit",status=>ok(status??1))})}
async function port(){return await new Promise((ok,no)=>{const s=net.createServer();s.on("error",no);s.listen(0,"127.0.0.1",()=>{const p=s.address().port;s.close(()=>ok(p))})})}
async function ready(url,p){for(let i=0;i<180;i++){if(p.exitCode!==null)throw Error("process exited "+p.exitCode);try{const r=await fetch(url);if(r.status<500)return}catch{} await new Promise(r=>setTimeout(r,1000))}throw Error("not ready "+url)}
(async()=>{let sitePort=await port(),proctorPort=await port();const secret=randomBytes(32).toString("hex"),docs=new Map();
if(realAssignments)for(const [file,[input,digest]] of Object.entries(inputs)){
  const bytes=fs.readFileSync(path.join(generated,"course-pdf-private",input));
  if(sha256(bytes)!==digest)throw Error("Unexpected assignment PDF digest for "+file);
  docs.set(file,bytes);
}
const channel=http.createServer((req,res)=>{
  if(req.headers.authorization!=="Bearer "+secret){res.writeHead(403).end();return}
  const file=new URL(req.url,"http://127.0.0.1").pathname.slice("/pdf/".length);
  const bytes=realAssignments?docs.get(file):Buffer.from("%PDF-1.4\n%%EOF\n");
  if(!bytes){res.writeHead(404).end();return}
  res.writeHead(200,{"content-type":"application/pdf","content-length":bytes.length}).end(bytes);
});
await new Promise(r=>channel.listen(0,"127.0.0.1",r));
const endpoint="http://127.0.0.1:"+channel.address().port+"/pdf";
if(realAssignments&&(await fetch(endpoint+"/"+docs.keys().next().value)).status!==403)throw Error("Unauthenticated assignment source was accepted");
const env={...process.env,PROCTOR_PORT:String(proctorPort),PROCTOR_DATA:path.join(out,"data"),PROCTOR_COURSE:path.join(course,"🔣️.json"),PROCTOR_MODE:"development"};
cache=fs.mkdtempSync(path.join(root,".cache/b/p/m/course-pdf-vite-"));
const mode=staticAssignments?"release":"prototype";
const ve={...env,SEMIO_BUILD_MODE:mode,SEMIO_VITE_CACHE_DIRECTORY:cache,SEMIO_VITE_RUNTIME_CHANNELS_V1:JSON.stringify([{name:"course-assignment-pdfs",endpoint,secret}])};
const config=["--config",path.join(course,"🏗️builder/🌐️vite/🟦️.ts"),"--configLoader","native","--mode",mode];
const vite=args=>child("repo",["tools","exec","vite","--",...args,...config],{cwd:bundle,env:ve});
if(staticAssignments){
  const siteRoot=path.join(out,"site");
  if(await childStatus(vite(["build","--outDir",siteRoot]))!==0)throw Error("Course static build failed");
  const filenames=fs.readdirSync(path.join(siteRoot,"assignments")).sort();
  if(JSON.stringify(filenames)!==JSON.stringify([...docs.keys()].sort()))throw Error("Unexpected static assignment inventory");
  for(const [file,original] of docs)if(sha256(fs.readFileSync(path.join(siteRoot,"assignments",file)))!==sha256(original))throw Error("Course static PDF digest mismatch for "+file);
  if(!fs.readFileSync(path.join(siteRoot,"index.html"),"utf8").includes("Content-Security-Policy"))throw Error("The release site is missing its content security policy");
  console.log("Release Vite build emitted six byte-identical localized assignment PDFs with the course document");
  channel.close();
  return;
}
const p=child(exe,["serve"],{env}); await ready("http://127.0.0.1:"+proctorPort+"/instance",p);
const site="http://127.0.0.1:"+sitePort, proctor="http://127.0.0.1:"+proctorPort;
const v=vite(["--host","127.0.0.1","--port",String(sitePort),"--strictPort"]);await ready(site,v);
if(realAssignments){
  for(const [file,original] of docs){
    const url=site+"/assignments/"+file;
    const head=await fetch(url,{method:"HEAD"}),response=await fetch(url);
    if(head.status!==200||response.status!==200||head.headers.get("content-type")!=="application/pdf"||Number(head.headers.get("content-length"))!==original.length||sha256(Buffer.from(await response.arrayBuffer()))!==sha256(original))throw Error("Assignment Vite delivery mismatch for "+file);
    console.log("Verified private assignment bytes through Vite "+file);
  }
}
const pe={...process.env,PLAYWRIGHT_BASE_URL:site,TEACHING_ARCHITECTURE_COURSE_E2E_TOPOLOGY:"dev",TEACHING_ARCHITECTURE_COURSE_E2E_PROCTOR:proctor,PLAYWRIGHT_BROWSERS_PATH:path.join(root,".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"),PLAYWRIGHT_LAST_RUN_OUTPUT_FILE:path.join(out,"last-run.json")};
const runner=["tools","exec","node","--",path.join(path.dirname(require.resolve("playwright/package.json",{paths:[path.join(course,"🎭️e2e")]})),"cli.js"),"test","--config",path.join(course,"🎭️e2e/🎚️config/🟦️.ts"),"--output",path.join(out,"results"),"--workers","1"];
const tests=args=>childStatus(child("repo",[...runner,...args],{env:pe}));
const boot=realAssignments?await tests(["--project","boot"]):0;
const status=boot||await tests(clipRouting?["--project","phone","--grep","a narrow phone can jump"]:["--project","desktop",realAssignments?"--grep":"--grep-invert","published PDF"]);
channel.close();for(const q of children)if(q.exitCode===null)q.kill("SIGTERM");process.exitCode=status;
})().catch(e=>{console.error(e);for(const q of children)if(q.exitCode===null)q.kill("SIGTERM");process.exit(1);});
for(const [signal,status] of [["SIGINT",130],["SIGTERM",143]])process.on(signal,()=>{for(const q of children)if(q.exitCode===null&&q.signalCode===null)q.kill("SIGTERM");process.exit(status)});
