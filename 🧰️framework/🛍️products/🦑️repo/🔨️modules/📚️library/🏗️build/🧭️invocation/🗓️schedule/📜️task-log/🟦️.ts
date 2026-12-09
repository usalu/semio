import {createHash} from "node:crypto";
import {appendFileSync,closeSync,existsSync,linkSync,mkdirSync,openSync,readSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {StringDecoder} from "node:string_decoder";

/** 📜️ The file name of the durable log of the task with a single-flight key: the SHA-256 of the key in lower-case hex, so the leader and every joiner of one build name the same file whatever their language or tree revision.
 * @see ../../../🗓️scheduler/🧪️tests/🛫️single-flight/task-log.json */
export function taskLogNameV1(key:string):string{return createHash("sha256").update(key).digest("hex")+".log";}

/** 📍️ The path of the durable log of a task below the machine-local cache of a workspace. */
export function taskLogPathV1(workspace:string,key:string):string{return join(workspace,".cache","f","task-logs",taskLogNameV1(key));}

/** 🚪️ Starts the log of the run the caller leads: a log of an earlier run of the same key is replaced, and when the environment names the run folder of this process (`SEMIO_RUN_DIRECTORY`) the log is a hard link to its `output.log`, so everything the launcher forwards, including the output of inherited child processes, lands in it while it is written. */
export function openTaskLogV1(path:string,environment:NodeJS.ProcessEnv):void{
 mkdirSync(join(path,".."),{recursive:true});rmSync(path,{force:true});
 const output=environment["SEMIO_RUN_DIRECTORY"]===undefined?undefined:join(environment["SEMIO_RUN_DIRECTORY"],"output.log");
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

/** 🔭️ Follows a task log from the start: each `read` answers the complete lines appended since the previous one (the log starts again when a new leader replaced it), `flush` the unfinished last line, and `tail` the last lines of everything read. */
export function followTaskLogV1(path:string,tailLines:number):Readonly<{read:()=>readonly string[];flush:()=>readonly string[];tail:()=>string;reset:()=>void}>{
 let offset=0,pending="",seen="",decoder=new StringDecoder("utf8");
 const read=():readonly string[]=>{
  let size:number;try{size=statSync(path).size;}catch{return[];}
  if(size<offset){offset=0;pending="";seen="";decoder=new StringDecoder("utf8");}
  if(size===offset)return[];
  const buffer=Buffer.alloc(size-offset),handle=openSync(path,"r");
  try{readSync(handle,buffer,0,buffer.length,offset);}finally{closeSync(handle);}
  offset+=buffer.length;const split=splitTaskLogLinesV1(pending,decoder.write(buffer));pending=split.pending;
  seen=(seen+split.lines.map(line=>line+"\n").join("")).split("\n").slice(-tailLines-1).join("\n");
  return split.lines;
 };
 const flush=():readonly string[]=>{const lines=[...read()];if(pending!==""){lines.push(pending);seen+=pending;pending="";}return lines;};
 return{read,flush,tail:()=>taskLogTailV1(seen,tailLines),reset:()=>{offset=0;pending="";seen="";decoder=new StringDecoder("utf8");}};
}
