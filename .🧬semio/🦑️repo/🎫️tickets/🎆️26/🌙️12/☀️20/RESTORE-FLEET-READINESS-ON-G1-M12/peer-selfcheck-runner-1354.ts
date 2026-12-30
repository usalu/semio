import {spawn} from "node:child_process";
import {assemblePeerNativeEvidence} from "./peer-native-selfcheck-1349.ts";

/** 🧪 Run only a synthetic POSIX shell self-check with bounded output and close wait. */
export async function scratchSelfCheck(script:string,report:string,parent:{binarySha256:string;sourceCutSha256:string;nativeSourceDigest:string},timeoutMs=500){
 if(process.platform==="win32"||timeoutMs<100||timeoutMs>5000||Buffer.byteLength(script)>1024||Buffer.byteLength(report)>8192)return {status:"unsupported"};
 return await new Promise<{status:string;evidence?:unknown}>(resolve=>{
  const child=spawn("/bin/sh",["-c",script],{detached:true,stdio:["ignore","pipe","ignore"],env:{REPORT:report,PATH:"/usr/bin:/bin"}});
  let bytes=0,parts:Buffer[]=[],reason="",finished=false,cleanup:ReturnType<typeof setTimeout>|undefined;
  const stop=(why:string)=>{if(reason)return;reason=why;try{if(child.pid&&child.pid>1)process.kill(-child.pid,"SIGKILL");}catch{}cleanup=setTimeout(()=>{child.stdout.destroy();finish();},1000);};
  const timer=setTimeout(()=>stop("timeout"),timeoutMs);
  const finish=(code:number|null=null)=>{if(finished)return;finished=true;clearTimeout(timer);if(cleanup)clearTimeout(cleanup);
   if(reason)return resolve({status:reason});
   try{const text=new TextDecoder("utf-8",{fatal:true}).decode(Buffer.concat(parts)),evidence=assemblePeerNativeEvidence(text,code??-1,parent);resolve(evidence?{status:"accepted",evidence}:{status:"refused"});}catch{resolve({status:"refused"});}
  };
  child.stdout.on("data",(chunk:Buffer)=>{bytes+=chunk.length;if(bytes>8192){parts=[];stop("oversize");}else parts.push(chunk);});
  child.on("error",()=>stop("spawn-error"));child.on("close",code=>finish(code));
 });
}
