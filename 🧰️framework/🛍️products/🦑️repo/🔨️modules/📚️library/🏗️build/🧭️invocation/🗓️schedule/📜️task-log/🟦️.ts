import {createHash} from "node:crypto";
import {appendFileSync,closeSync,existsSync,fstatSync,linkSync,mkdirSync,openSync,readSync,rmSync,statSync,writeFileSync,type BigIntStats} from "node:fs";
import {join} from "node:path";
import {StringDecoder} from "node:string_decoder";
import display from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📜️ The file name of the durable log of the task with a single-flight key: the SHA-256 of the key in lower-case hex, so the leader and every joiner of one build name the same file whatever their language or tree revision.
 * @see ../../../🗓️scheduler/🧪️tests/🛫️single-flight/task-log.json */
export function taskLogNameV1(key:string):string{return createHash("sha256").update(key).digest("hex")+".log";}

/** 📍️ The path of the durable log of a task below the machine-local cache of a workspace. */
export function taskLogPathV1(workspace:string,key:string):string{return join(workspace,".cache","f","task-logs",taskLogNameV1(key));}

function runOutputPath(environment?:NodeJS.ProcessEnv):string|undefined{
 const directory=environment?.SEMIO_RUN_DIRECTORY;
 return directory===undefined?undefined:join(directory,"output.log");
}

function outputIdentity(path:string|undefined):BigIntStats|undefined{
 if(path===undefined)return undefined;
 try{return statSync(path,{bigint:true});}catch{return undefined;}
}

/** 🚪️ Starts the log of the run the caller leads: a log of an earlier run of the same key is replaced, and when the environment names the run folder of this process (`SEMIO_RUN_DIRECTORY`) the log is a hard link to its `output.log`, so everything the launcher forwards, including the output of inherited child processes, lands in it while it is written. */
export function openTaskLogV1(path:string,environment:NodeJS.ProcessEnv):void{
 mkdirSync(join(path,".."),{recursive:true});rmSync(path,{force:true});
 const output=runOutputPath(environment);
 if(output!==undefined&&existsSync(output))try{linkSync(output,path);return;}catch{}
 writeFileSync(path,"");
}

/** 🧾️ Appends text, ended by a line break, to the log of a task: the cause of a failure that no child printed. */
export function appendTaskLogV1(path:string,text:string):void{appendFileSync(path,text.endsWith("\n")?text:text+"\n");}

/** 🧩️ Splits what is read of a growing log into its complete lines and the unfinished last line, which waits for its line break (`flush` ends it). */
export function splitTaskLogLinesV1(pending:string,chunk:string):Readonly<{lines:readonly string[];pending:string}>{
 const parts=(pending+chunk).split("\n"),rest=parts.pop()!;
 return{lines:parts.map(line=>line.endsWith("\r")?line.slice(0,-1):line),pending:rest};
}

/** 🔚️ The last `lines` lines of a log text without trailing line breaks, line breaks normalized to `\n`. */
export function taskLogTailV1(text:string,lines:number):string{
 const rows=text.replace(/\r\n/gu,"\n").replace(/\n+$/u,"").split("\n");
 return text.replace(/\n+$/u,"")===""?"":rows.slice(-lines).join("\n");
}

/** 🔭️ Replays complete lines from a growing task log in bounded reads, suppressing replay into the same physical output. */
export function followTaskLogV1(path:string,tailLines:number,environment?:NodeJS.ProcessEnv,readBytes:(fd:number,buffer:Uint8Array,length:number,position:number)=>number=(fd,buffer,length,position)=>readSync(fd,buffer,0,length,position)):Readonly<{read:(emit:(line:string)=>void)=>void;flush:(emit:(line:string)=>void)=>void;tail:()=>string;reset:()=>void}>{
 const output=runOutputPath(environment),limit=display.const.maximumLineBytes,marker=display.const.truncationMarker;
 let own=outputIdentity(output),offset=0,pending="",pendingBytes=0,overflow=false,seen="",decoder=new StringDecoder("utf8");
 const reset=():void=>{offset=0;pending="";pendingBytes=0;overflow=false;seen="";decoder=new StringDecoder("utf8");};
 const append=(text:string):void=>{
  if(overflow)return;
  const bytes=Buffer.byteLength(text);
  if(pendingBytes+bytes<=limit+1){pending+=text;pendingBytes+=bytes;return;}
  for(const char of text){const size=Buffer.byteLength(char);if(pendingBytes+size>limit+1){overflow=true;break;}pending+=char;pendingBytes+=size;}
 };
 const finish=(terminated:boolean):string=>{
  let line=terminated&&!overflow&&pending.endsWith("\r")?pending.slice(0,-1):pending;
  const truncated=overflow||Buffer.byteLength(line)>limit;
  if(truncated){let prefix="",bytes=0;for(const char of line){const size=Buffer.byteLength(char);if(bytes+size>limit)break;prefix+=char;bytes+=size;}line=prefix+marker;}
  pending="";pendingBytes=0;overflow=false;return line;
 };
 const read=(emit:(line:string)=>void):void=>{
  let handle:number;try{handle=openSync(path,"r");}catch{return;}
  try{
   const source=fstatSync(handle,{bigint:true});
   own??=outputIdentity(output);
   if(own!==undefined&&source.ino!==0n&&source.dev===own.dev&&source.ino===own.ino){reset();return;}
   const size=Number(source.size);
   if(size<offset)reset();
   if(size===offset)return;
   const buffer=Buffer.alloc(Math.min(65536,size-offset));
   while(offset<size){
    const count=readBytes(handle,buffer,Math.min(buffer.length,size-offset),offset);if(count<=0)break;
    offset+=count;const parts=decoder.write(buffer.subarray(0,count)).split("\n");
    for(let i=0;i<parts.length;i++){append(parts[i]!);if(i+1<parts.length){const line=finish(true);seen=(seen+line+"\n").split("\n").slice(-tailLines-1).join("\n");emit(line);}}
   }
  }finally{closeSync(handle);}
 };
 const flush=(emit:(line:string)=>void):void=>{read(emit);if(pending!==""||overflow){const line=finish(false);seen+=line;emit(line);}};
 return{read,flush,tail:()=>taskLogTailV1(seen,tailLines),reset};
}
