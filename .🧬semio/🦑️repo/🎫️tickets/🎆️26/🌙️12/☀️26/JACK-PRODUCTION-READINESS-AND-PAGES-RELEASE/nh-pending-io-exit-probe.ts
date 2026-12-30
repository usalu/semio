import {dlopen,FFIType,ptr} from "bun:ffi";
import {spawn} from "node:child_process";
import {unlink} from "node:fs/promises";
import {join} from "node:path";
import {randomBytes} from "node:crypto";

if(process.platform!=="darwin"&&process.platform!=="linux")throw Error("FIFO probe requires macOS or Linux");
const fifo=join(import.meta.dirname,"🗑️generated","io-"+randomBytes(6).toString("hex")),library=dlopen(process.platform==="darwin"?"/usr/lib/libSystem.B.dylib":"libc.so.6",{mkfifo:{args:[FFIType.ptr,FFIType.u32],returns:FFIType.i32}}),path=Buffer.from(fifo+"\0");
if(library.symbols.mkfifo(ptr(path),0o600)!==0)throw Error("Private FIFO creation failed");library.close();
const script=`import {open} from "node:fs/promises";void open(${JSON.stringify(fifo)},"r");setTimeout(()=>console.log("deadline"),50);`;
const child=spawn(process.execPath,["-e",script],{stdio:["ignore","pipe","pipe"]});let stdout="";child.stdout.setEncoding("utf8");child.stdout.on("data",chunk=>{stdout+=chunk;});
try{
 const result=await Promise.race([new Promise<{kind:string;code:number|null}>(resolve=>child.once("exit",code=>resolve({kind:"exited",code}))),new Promise<{kind:string;code:null}>(resolve=>setTimeout(()=>resolve({kind:"timeout",code:null}),1000))]);
 if(result.kind==="timeout"){child.kill("SIGKILL");child.stdout.destroy();child.stderr.destroy();child.unref();}
 console.log(JSON.stringify({result:result.kind,code:result.code,deadlineObserved:stdout.includes("deadline")}));
}finally{await unlink(fifo).catch(()=>{});}
