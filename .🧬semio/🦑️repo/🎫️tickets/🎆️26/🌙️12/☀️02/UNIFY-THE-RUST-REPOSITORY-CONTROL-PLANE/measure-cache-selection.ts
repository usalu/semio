import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {once} from "node:events";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createInterface} from "node:readline";
import {semioSelectFilesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🟦️.ts";
import {decodeCacheSelectionV1,encodeCacheSelectionInventoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/📥️cache-inputs/🔍️selection/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/📥️cache-inputs/🔍️selection/🔣️.json" with {type:"json"};

const [sealed,worker]=process.argv.slice(2);
if(!sealed||!worker)throw Error("Held source cut and compiled selection worker required");
const rows=readFileSync(join(sealed,".snapshot.rows")),receipt=JSON.parse(readFileSync(join(sealed,".snapshot.json"),"utf8"));
if(createHash("sha256").update(rows).digest("hex")!==receipt.digest)throw Error("Held source rows differ");
const paths=rows.toString("utf8").split("\n").filter(line=>line.startsWith("f\t")).map(line=>line.split("\t")[1]!).sort();
if(paths.length!==receipt.files)throw Error("Held source file count differs");
const project=JSON.parse(readFileSync(join(sealed,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📋️project.json"),"utf8"));
const include=project.targets["test-discover"].inputs.filter((pattern:string)=>pattern.startsWith("{workspaceRoot}/")).map((pattern:string)=>pattern.slice("{workspaceRoot}/".length));
const signal=new AbortController().signal;
const policy=schema.definitions.Port.const;
const old:number[]=[],cold:number[]=[],warm:number[]=[],encoding:number[]=[],admission:number[]=[],frame:number[]=[];
const request=JSON.stringify({version:1,kind:"query",include,exclude:[]})+"\n";
const key=(selected:string[])=>createHash("sha256").update(JSON.stringify(selected)).digest("hex");
let expected:string|undefined,count=0,bytes=0,resultBytes=0;
function retain(){
 const started=performance.now(),selected=semioSelectFilesV1(paths,include,[]);
 old.push(performance.now()-started);expected=key(selected);count=selected.length;
}
async function native(){
 const started=performance.now(),payload=await encodeCacheSelectionInventoryV1(paths,signal);
 if(!payload)throw Error("Actual cut did not meet the selection inventory bound");
 encoding.push(performance.now()-started);bytes=Buffer.byteLength(payload);
 const child=spawn(worker,[policy.argument],{stdio:["pipe","pipe","inherit"]}),exit=once(child,"exit"),line=createInterface({input:child.stdout})[Symbol.asyncIterator]();
 const send=(text:string)=>new Promise<void>((ok,reject)=>child.stdin.write(text,error=>error?reject(error):ok()));
 const admissionStart=performance.now();
 try{
  if((await line.next()).value!==policy.ready)throw Error("Unexpected native handshake");
  await send(payload);
  if(JSON.parse((await line.next()).value).kind!=="ready")throw Error("Held inventory refused");
  admission.push(performance.now()-admissionStart);
  let exact:string|undefined;
  for(let n=0;n<2;n++){
   const queryStart=performance.now();
   await send(request);
   const reply=(await line.next()).value;
   const packet=JSON.parse(reply);
   if(packet.kind!=="selection")throw Error("Real task patterns refused");
   const selected=decodeCacheSelectionV1(paths,packet.indices);
   const now=performance.now();
   resultBytes=Buffer.byteLength(reply);
   if(n===0){frame.push(now-queryStart);cold.push(now-started);}else warm.push(now-queryStart);
   const observed=key(selected);
   if(exact!==undefined&&observed!==exact)throw Error("Native requery differed");
   exact=observed;
  }
  await send('{"version":1,"kind":"finish"}\n');child.stdin.end();
  if((await exit)[0]!==0)throw Error("Native child did not retire normally");
  return exact;
 }finally{if(child.exitCode===null&&child.signalCode===null)child.kill();}
}
for(let n=0;n<7;n++){
 let actual:string|undefined;
 if(n%2===0){retain();actual=await native();}else{actual=await native();retain();}
 if(actual!==expected)throw Error("Retained and native selections differ");
}
const describe=(ms:number[])=>({samples:ms,median:[...ms].sort((a,b)=>a-b)[ms.length>>1]});
console.log(JSON.stringify({version:1,cut:receipt.digest,includes:include,inventory:paths.length,selected:count,selection:expected,encodedBytes:bytes,perQueryResultBytes:resultBytes,ms:{retained:describe(old),nativeFirst:describe(cold),nativeWarm:describe(warm),encoding:describe(encoding),admission:describe(admission),firstQuery:describe(frame)}}));
