/** 🏷️ The error of a slice worker keeps what names the refused place across the process boundary: the old message carried only text and stack, so the service log lost `root` and `entry` of an `EPERM` and could not print its `where:` line. Judged with a real child process over the real IPC channel. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {spawn} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {createProcessWorkerV1,errorMessageV1,errorOfMessageV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs";
import {deniedPlaceOfV1} from "../../🏛️service/🧯️failure/🟨️.mjs";
import {EventEmitter} from "node:events";
import Ajv from "ajv";
import fixture from "./🔣️.json";

const base=mkdtempSync(join(tmpdir(),"worker-error-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const processModule=pathToFileURL(join(import.meta.dir,"..","..","🏗️composition","🌐️host","👷️slice-pool","🧵️process","🟨️.mjs")).href;

test("a result arriving after exit remains readable until IPC drains",async()=>{
 expect(new Ajv().validate({type:"object",required:["graph","message"],properties:{graph:{type:"object"},message:{const:"done"}},additionalProperties:false},fixture)).toBe(true);
 const child=Object.assign(new EventEmitter(),{pid:12345,exitCode:null,signalCode:null,connected:true,stderr:new EventEmitter(),send:()=>true});let spool="";
 const worker=createProcessWorkerV1("unused",{},process.env,{spawn:(_url:unknown,_args:unknown,options:{env:Record<string,string>})=>{spool=options.env.SEMIO_SLICE_SPOOL!;return child;}}),messages:unknown[]=[],order:string[]=[];
 worker.on("message",(message:unknown)=>{messages.push(message);order.push("message");});
 const exited=new Promise<void>(resolve=>worker.on("exit",()=>{order.push("exit");resolve();}));
 const graphFile=join(spool,"graph.json");writeFileSync(graphFile,JSON.stringify(fixture.graph));child.emit("exit",0,null);
 await new Promise<void>(resolve=>setImmediate(resolve));
 child.emit("message",{type:fixture.message,graphFile});child.emit("disconnect");child.emit("close",0,null);
 await exited;
 expect(messages).toEqual([{type:fixture.message,graph:fixture.graph}]);expect(order).toEqual(["message","exit"]);
});

const runChild=(body:string)=>new Promise<any>((resolve,reject)=>{
  const file=join(base,"child-"+Math.random().toString(16).slice(2)+".mjs");
  writeFileSync(file,`import {errorMessageV1,parentPort} from ${JSON.stringify(processModule)};\n${body}\n`);
  const worker=createProcessWorkerV1(pathToFileURL(file),{},{});
  worker.on("message",message=>resolve(message));worker.on("error",reject);worker.on("exit",code=>reject(Error("child exited "+code+" before sending its result")));
});

test("a real slice worker cannot turn an invalid result spool into an unhandled host rejection",async()=>{
 const arrived=await runChild(`const {join}=await import("node:path"),{writeFileSync}=await import("node:fs");
 const graphFile=join(process.env.SEMIO_SLICE_SPOOL,"graph.json");
 writeFileSync(graphFile,"{");
 process.send({type:"done",graphFile});`);
 expect(arrived).toMatchObject({type:"error",message:expect.stringMatching(/^Slice result unreadable: /u)});
},20000);

test("a real child process that fails with a refused place hands root, entry, code and errno to the service; the old text-and-stack message loses them",async()=>{
  const refused=`const error=Object.assign(Error("Relative filesystem fstatat failed (EPERM)"),{code:"EPERM",errno:-1,root:"/Users/w/Documents/semio",entry:"inner"});`;
  const modern=await runChild(refused+`parentPort.postMessage({type:"error",...errorMessageV1(error)});`);
  const arrived=errorOfMessageV1(modern);
  expect(arrived.message).toBe("Relative filesystem fstatat failed (EPERM)");
  expect(arrived).toMatchObject({code:"EPERM",errno:-1,root:"/Users/w/Documents/semio",entry:"inner"});
  expect(deniedPlaceOfV1(arrived)).toBe("root=/Users/w/Documents/semio entry=inner code=EPERM");
  const legacy=await runChild(refused+`parentPort.postMessage({type:"error",message:String(error.message),stack:String(error.stack)});`);
  expect(deniedPlaceOfV1(Object.assign(new Error(legacy.message),{stack:legacy.stack})),"without the data the place is gone").toBeUndefined();
},20000);

test("a refusal of the graph keeps its name and values and wins over a plain code, text without data stays an error without extras",()=>{
  const refusal=Object.assign(new Error("unserved build.graph.wanted-expired {}"),{name:"RepoError",code:"unserved",key:"build.graph.wanted-expired",values:{wanted:3}});
  const arrived=errorOfMessageV1({type:"error",...errorMessageV1(refusal)});
  expect(arrived).toMatchObject({name:"RepoError",code:"unserved",key:"build.graph.wanted-expired",values:{wanted:3}});
  const plain=errorOfMessageV1({type:"error",message:"boom",stack:"Error: boom\n    at x"});
  expect(plain.message).toBe("boom");expect(plain.stack).toBe("Error: boom\n    at x");expect(plain.root).toBeUndefined();expect(plain.code).toBeUndefined();
  expect(errorMessageV1("text")).toEqual({message:"text",stack:""});
  expect(errorMessageV1(Object.assign(new Error("x"),{root:7,entry:{},code:"E",errno:1.5})).data).toEqual({code:"E"});
});

test.skipIf(process.platform==="win32")("a slice worker starts in the replacement workspace after the resident cwd is removed",async()=>{
  const root=join(base,"workspace"),old=join(base,"retired"),worker=join(base,"cwd-worker.mjs"),resident=join(base,"resident.mjs");
  mkdirSync(root);
  writeFileSync(worker,'process.send({cwd:process.cwd()});');
  writeFileSync(resident,[
    'import {mkdirSync,renameSync,rmSync} from "node:fs";',
    'import {createProcessWorkerV1} from '+JSON.stringify(processModule)+';',
    'renameSync('+JSON.stringify(root)+','+JSON.stringify(old)+');mkdirSync('+JSON.stringify(root)+');rmSync('+JSON.stringify(old)+',{recursive:true});',
    'const worker=createProcessWorkerV1('+JSON.stringify(worker)+',{root:'+JSON.stringify(root)+'},process.env);',
    'worker.on("message",message=>console.log(JSON.stringify(message)));worker.on("error",error=>{console.error(error);process.exitCode=1;});worker.on("exit",code=>{if(code)process.exitCode=code;});'
  ].join("\n"));
  const result=await new Promise<{code:number|null;out:string;err:string}>((resolve,reject)=>{
    const child=spawn(process.execPath,[resident],{cwd:root,stdio:["ignore","pipe","pipe"]});let out="",err="";
    child.stdout.on("data",chunk=>out+=chunk);child.stderr.on("data",chunk=>err+=chunk);
    child.on("error",reject);child.on("close",code=>resolve({code,out,err}));
  });
  expect(result.code,result.err).toBe(0);
  expect(JSON.parse(result.out.trim()).cwd).toBe(realpathSync(root));
});
