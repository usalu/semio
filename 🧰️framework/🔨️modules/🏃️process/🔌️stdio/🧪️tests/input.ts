import {expect, test} from "bun:test";
import {spawn, spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";

type FiniteCase = Readonly<{case:string;prefix:string;expected:number}>;
type FinitePort = Readonly<{argument:string;maximumInputMilliseconds:number;maximumRequestBytes?:number}>;

/** 📥️ Exercises a standalone finite worker with a real inherited pipe. */
export function verifyFiniteInputV1(executable:string|undefined,port:FinitePort,cases:readonly FiniteCase[]):void{
 for(const row of cases){
  test.skipIf(!executable||(row.case==="cancel"&&process.platform==="win32"))(port.argument+" "+row.case,async()=>{
   if(row.case==="cancel"){
    const oracle=fileURLToPath(new URL("./cancel.py",import.meta.url));
    const result=spawnSync(process.env.SEMIO_TOOL_PYTHON??"python3",["-I",oracle,executable!,port.argument,row.prefix,String(port.maximumInputMilliseconds)],{encoding:"utf8",timeout:port.maximumInputMilliseconds+3000});
    expect(result.status,result.stderr).toBe(0);
    expect(JSON.parse(result.stdout)).toEqual({exit:row.expected,bytes:0});
    return;
   }
   const child=spawn(executable!,[port.argument],{stdio:["pipe","pipe","pipe"]});
   const exit=new Promise<number|null>((resolve,reject)=>{child.once("error",reject);child.once("close",resolve);});
   const deadline=setTimeout(()=>child.kill("SIGKILL"),port.maximumInputMilliseconds+3000);
   const stdout:Buffer[]=[];
   child.stdout.on("data",chunk=>stdout.push(chunk));
   child.stderr.resume();
   try{
    child.stdin.write(row.prefix);
    if(row.case==="malformed")child.stdin.end();
    else{
     await new Promise<void>((resolve,reject)=>child.stdin.write(Buffer.alloc(Math.min(2*1024*1024,Math.floor((port.maximumRequestBytes??4*1024*1024)/2)),32),error=>error?reject(error):resolve()));
    }
    expect(await exit).toBe(row.expected);
    expect(Buffer.concat(stdout).length).toBe(0);
   }finally{
    clearTimeout(deadline);
    child.stdin.destroy();
    if(child.exitCode===null&&child.signalCode===null)child.kill("SIGKILL");
   }
  },port.maximumInputMilliseconds+4000);
 }
}
