/** 🧾️ Contract: a closure leaf whose change time alone moved is unchanged, a leaf edited between the proof's capture and the child's read is a typed concurrent edit that a fresh capture cures within the bounded `snapshot` attempts, and an edit that never settles fails typed after them; replayed through the real closure read child and checked against an independent Python oracle.
 * @see ./🔣️.json */
import{test,expect}from"bun:test";
import{chmodSync,lstatSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{spawnSync}from"node:child_process";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createHash}from"node:crypto";
import{brotliCompressSync}from"node:zlib";
import{fileURLToPath,pathToFileURL}from"node:url";
import cases from"./🔣️.json";
import closures from"../../🧬️schema/🔣️.json";
import churn from"../../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🔣️.json";
import{ConcurrentEditErrorV1,retryOnConcurrentEditV1}from"../../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import{descriptorDriftV1}from"../../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧷️descriptor/🟦️.ts";
import{testPythonV1}from"../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{closureReadFailureV1}from"../../📡️session/🟦️.ts";

const sha=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex"),P=closures.definitions.Protocol.const,python=testPythonV1();
const worker=fileURLToPath(new URL("../../👷️closure-read-worker/🟨️.mjs",import.meta.url)),oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),casesPath=fileURLToPath(new URL("./🔣️.json",import.meta.url)),churnPath=fileURLToPath(new URL("../../../../../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🔣️.json",import.meta.url));
const stamp=(path:string)=>{const row=lstatSync(path,{bigint:true});return[row.dev,row.ino,row.mode,row.nlink,row.size,row.mtimeNs,row.ctimeNs].join(":");};
const content=(label:string)=>{const body=JSON.stringify({value:label}),header=JSON.stringify({authorityObservations:[],blocks:[],digest:sha(label),observations:[],resultSha256:sha(body)});return brotliCompressSync(Buffer.from(header+"\n"+body));};
const read=(root:string,path:string,captured:string)=>{
 const packet=JSON.stringify({files:[{path,stamp:captured,kind:"inference",bytes:lstatSync(path).size}],imageRoot:root,remainingBytes:P.maximumProofBytes,root:process.cwd()});
 const input=JSON.stringify({version:1,maximumReplyBytes:16764800})+"\n"+packet+"\nnull\n";
 const run=spawnSync(process.versions.bun?"node":process.execPath,["--input-type=module","-e","const module=await import(process.argv[1]);await module.runCapturedBuildSourceV1();",pathToFileURL(worker).href],{input,cwd:root,encoding:"utf8",maxBuffer:P.maximumResultBytes});
 return JSON.parse(run.stdout.split("\n").find(Boolean)!);
};
const mutate=(step:string,path:string,at:number)=>{
 if(step==="touch"){const before=lstatSync(path,{bigint:true}).ctimeNs;chmodSync(path,lstatSync(path).mode&0o7777);if(lstatSync(path,{bigint:true}).ctimeNs===before){const wait=Date.now()+20;while(Date.now()<wait);chmodSync(path,lstatSync(path).mode&0o7777);}expect(lstatSync(path,{bigint:true}).ctimeNs).not.toBe(before);}
 if(step==="edit"){writeFileSync(path,content("edit-"+at));utimesSync(path,new Date(2e9+at*1000),new Date(2e9+at*1000));}
};

test("drift classification is the same table in every language and equals the independent oracle",()=>{
 const answer=python?JSON.parse(Bun.spawnSync([python,"-I",oracle,casesPath,churnPath]).stdout.toString()):undefined;
 for(const row of cases.drift){expect(descriptorDriftV1(row.expected,row.actual),row.id).toBe((row.verdict) as never);if(answer)expect(answer.drift[row.id],row.id).toBe(row.verdict);}
});

test.skipIf(process.platform==="win32")("the real closure read child accepts a moved change time, retries a real edit from a fresh capture and fails a persistent mismatch typed",async()=>{
 const answer=python?JSON.parse(Bun.spawnSync([python,"-I",oracle,casesPath,churnPath]).stdout.toString()):undefined,root=mkdtempSync(join(tmpdir(),"ms-"));
 try{
  for(const scenario of cases.scenarios){
   const path=join(root,scenario.id+".json");writeFileSync(path,content("base"));
   const reports:string[]=[];let attempts=0,result:Record<string,unknown>;
   try{
    const value=await retryOnConcurrentEditV1("snapshot",async attempt=>{
     attempts=attempt;
     const captured=stamp(path);mutate(scenario.steps[attempt-1]!,path,attempt);
     const reply=read(root,path,captured);
     if(reply.failure)throw closureReadFailureV1(reply.failure,path,reply);
     return reply;
    },{environment:{LANG:"en_US.UTF-8"},modifiedAgeMs:()=>undefined,sleep:async()=>{},onRetry:event=>reports.push(event.text)});
    expect(value.rows).toHaveLength(1);expect(value.rows[0].hash).toBe(sha(readFileSync(path)));
    result={result:"ok",attempts};
   }catch(error){
    expect(error).toBeInstanceOf(ConcurrentEditErrorV1);expect((error as ConcurrentEditErrorV1).code).toBe("SEMIO_CONCURRENT_EDIT");expect((error as ConcurrentEditErrorV1).reason).toBe("descriptor");
    result={result:"fails",attempts};
   }
   expect(result,scenario.id).toEqual(answer?answer.scenarios[scenario.id]:result);
   expect(attempts).toBeLessThanOrEqual(churn.definitions.Protocol.const.profiles.snapshot.maximumAttempts);
   expect(reports.length,scenario.id).toBe(attempts-1);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);
