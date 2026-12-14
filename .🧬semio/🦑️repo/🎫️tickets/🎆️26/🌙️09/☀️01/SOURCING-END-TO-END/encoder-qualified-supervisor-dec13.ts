import {strict as assert} from "node:assert";
import {spawn} from "node:child_process";
import {createWriteStream} from "node:fs";
import {mkdir,realpath,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {createInterface} from "node:readline";
import {fileURLToPath} from "node:url";
import {stageEncoderV1} from "./encoder-qualified-stage-dec13.ts";

export async function qualifyEncoderV1(name:string){
 assert.match(name,/^encoder-qualified-[a-z0-9-]+$/u);const ticket=await realpath(import.meta.dir),generated=await realpath(join(ticket,"🗑️generated")),attempt=join(generated,name);await mkdir(attempt,{mode:0o700});
 const manifest=join(ticket,"catalog-workflow-encoder","Cargo.toml"),capture=join(attempt,"capture.json"),destination=join(attempt,process.platform==="win32"?"catalog-workflow-encoder.exe":"catalog-workflow-encoder");
 const args=["cargo","--store=shared","--configuration=prototype","--parallelism=1",`--capture=${capture}`,"--hold","--","build","--offline","--manifest-path",manifest,"--bin","catalog-workflow-encoder"];
 const log=createWriteStream(join(attempt,"owner.log"),{flags:"wx",mode:0o600});const child=spawn("repo",args,{cwd:resolve(ticket,"../../../../../../.."),env:{...process.env,SEMIO_OFFLOAD:"never"},stdio:["pipe","pipe","pipe"]});
 let cancelled=false;const stop=()=>{cancelled=true;child.kill("SIGTERM");};process.once("SIGINT",stop);process.once("SIGTERM",stop);child.stderr.pipe(log,{end:false});let staged:Awaited<ReturnType<typeof stageEncoderV1>>|undefined;let failure:unknown;
 const done=new Promise<{code:number|null;signal:NodeJS.Signals|null}>((resolveDone,reject)=>{child.once("error",reject);child.once("exit",(code,signal)=>resolveDone({code,signal}));});
 try{
  for await(const line of createInterface({input:child.stdout,crlfDelay:Infinity})){log.write(line+"\n");let record:any;try{record=JSON.parse(line);}catch{continue;}if(record?.reason!=="semio-cargo-held")continue;assert.equal(staged,undefined);assert.equal(cancelled,false);staged=await stageEncoderV1(capture,record,manifest,destination);assert.equal(cancelled,false);child.stdin.end();}
 }catch(error){failure=error;child.stdin.end();child.kill("SIGTERM");}
 const result=await done;log.end();process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);if(failure)throw failure;assert.equal(result.signal,null);assert.equal(result.code,0);assert.ok(staged,"successful held encoder required");assert.equal(cancelled,false);await writeFile(join(attempt,"qualified.json"),JSON.stringify(staged)+"\n",{flag:"wx",mode:0o600});console.log(JSON.stringify({kind:"encoder-qualified",...staged}));
}
if(resolve(process.argv[1]??"")===fileURLToPath(import.meta.url)){const [name,...extra]=process.argv.slice(2);assert.ok(name&&extra.length===0);await qualifyEncoderV1(name);}
