import {EventEmitter} from "node:events";
import {mkdirSync,writeFileSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const {createProcessWorkerV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs")).href);

const root=join(import.meta.dir,"🗑️generated","slice-probe");mkdirSync(root,{recursive:true});writeFileSync(join(root,"package.json"),"{}");writeFileSync(join(root,"📋️project.json"),"{}");
const child=Object.assign(new EventEmitter(),{pid:12345,exitCode:null,signalCode:null,connected:true,stderr:new EventEmitter(),send:()=>true});let spool="";
const worker=createProcessWorkerV1("unused",{root},{},{spawn:(_url:unknown,_args:unknown,options:{env:Record<string,string>})=>{spool=options.env.SEMIO_SLICE_SPOOL!;return child;}}),messages:unknown[]=[];
worker.on("message",(message:unknown)=>messages.push(message));worker.on("exit",()=>{});
const file=join(spool,"graph.json");writeFileSync(file,JSON.stringify({projects:["test"]}));
child.emit("exit",0,null);await new Promise(resolve=>setTimeout(resolve,30));const existsBeforeMessage=existsSync(file);
child.emit("message",{type:"done",graphFile:file});await new Promise(resolve=>setTimeout(resolve,30));child.emit("close",0,null);await new Promise(resolve=>setTimeout(resolve,30));
console.log(JSON.stringify({existsBeforeMessage,messages}));
