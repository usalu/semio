/** 🛠️ Runs the managed installer and retains Cargo diagnostics from its JSON progress stream. */
import {mkdirSync,openSync,writeSync,closeSync} from "node:fs";
import {join} from "node:path";

const directory=join(import.meta.dir,"🗑️generated");
mkdirSync(directory,{recursive:true});
const log=join(directory,"repo-install-"+new Date().toISOString().replaceAll(":","-")+".log");
const descriptor=openSync(log,"wx");
console.log("Installer output will be retained in",log);

const operation=process.argv[2]??"install";
if(operation!=="install"&&operation!=="build")throw Error("Expected build or install");
const candidate=process.argv[3];
const child=Bun.spawn([candidate??"repo","--language=en","run","repo-mcp:"+operation,"--output=stream"],{env:candidate?{...process.env,SEMIO_REPO_BINARY:candidate}:process.env,stdin:"inherit",stdout:"pipe",stderr:"pipe"});
process.on("SIGINT",()=>child.kill("SIGINT"));
process.on("SIGTERM",()=>child.kill("SIGTERM"));

function receive(line){
  writeSync(descriptor,line+"\n");
  if(line.startsWith('{"reason":')){
    let event;
    try{event=JSON.parse(line);}catch{return;}
    if(event.reason==="compiler-message"&&event.message?.level==="error"){
      console.error(event.message.rendered??event.message.message);
    }
    if(event.reason==="build-finished")console.log("Cargo build finished",event.success);
    return;
  }
  if(/^(?:\s*thread .* panicked at|error(?:\[E\d+\])?:|internal error:|.* failed with exit code|Snapshot [a-f\d]+ captured:| *Finished (?:`|release)|\[(?:implementation|green|green-heal)\]|\[capacity\].*admitted)/i.test(line)){
    console.log(line.slice(0,1200));
  }
}

async function observe(stream){
  const decoder=new TextDecoder();
  let remainder="";
  for await(const chunk of stream){
    const lines=(remainder+decoder.decode(chunk,{stream:true})).split("\n");
    remainder=lines.pop();
    for(const line of lines)receive(line);
  }
  remainder+=decoder.decode();
  if(remainder)receive(remainder);
}

try{
  const [,,code]=await Promise.all([observe(child.stdout),observe(child.stderr),child.exited]);
  process.exitCode=code;
}finally{
  closeSync(descriptor);
}
