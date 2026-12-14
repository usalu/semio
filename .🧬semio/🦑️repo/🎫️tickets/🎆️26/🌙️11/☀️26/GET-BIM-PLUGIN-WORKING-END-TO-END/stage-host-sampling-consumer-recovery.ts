import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),target=join(generated,"host-sampling-consumer-recovery");
const metrics="🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🛰️collector";
const broken="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💥️broken";
const hash=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):string {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(hash(bytes)!==digest)throw Error("Changed source "+path);
  return bytes.toString();
}
function replace(body:string,before:string,after:string):string {
  if(body.split(before).length!==2)throw Error("Unexpected transition scope for "+before);
  return body.replace(before,()=>after);
}
const sources=[
 [metrics+"/🔌️host/🟦️.ts","42b1b3e064eed37de900c0a88ea8fc6f749fdd378127741f3f3ea4152a0763d6"],
 [metrics+"/🟦️.ts","9ca348d5b66baa81e8eae8903d5558e59fa759c6e296e2836840ada1a4628ac6"],
 [metrics+"/🧪️tests/🟦️.ts","baff03b017ac3ceea89f06592d04145aafeb1ef75122b932a7f860b7b84a383f"],
 [broken+"/🛰️shard/🟦️.ts","070fb5da41ceea623c47f796eb2fb7d187610c41270d96b0e55d12df37593196"],
 [broken+"/🧪️tests/🔁️continuous/🟦️.ts","65a7fe762476ebf8c01721bda68a713883862ffadb83cf4c8d114b13f4710bb6"],
];
if(existsSync(target))throw Error("Destination exists");
const parser=new Bun.Transpiler({loader:"ts",target:"bun"});
const outputs=[];
for(const [path,live] of sources){
  let body=verified(path,live);
  if(path.endsWith("/🛰️collector/🔌️host/🟦️.ts")){
    body=replace(body,"import {hostAvailableOrFreeBytesV1}", "import {hostAvailableBytesV1}");
    body=replace(body,"  memory:()=>({totalBytes:totalmem(),freeBytes:hostAvailableOrFreeBytesV1()}),",
      `  memory:()=>{
   const freeBytes=hostAvailableBytesV1();
   return {totalBytes:totalmem(),...freeBytes===undefined?{}:{freeBytes}};
  },`);
  }else if(path.endsWith("/🛰️collector/🟦️.ts")){
    body=replace(body,"memory?():Readonly<{totalBytes:number;freeBytes:number}>","memory?():Readonly<{totalBytes:number;freeBytes?:number}>");
  }else if(path.endsWith("/🛰️collector/🧪️tests/🟦️.ts")){
    const line=' expect(run("memory",{})).toEqual({});';
    body=replace(body,line,' expect(run("memory",{memory:()=>({totalBytes:16*1024*MEGABYTE})})).toEqual({"host.memory.total":16*1024*MEGABYTE});\n'+line);
  }else if(path.endsWith("/💥️broken/🛰️shard/🟦️.ts")){
    body=replace(body,"const availableBytes=():number=>","const availableBytes=():number|undefined=>");
    body=replace(body,"{hostAvailableOrFreeBytesV1:()=>number}).hostAvailableOrFreeBytesV1()","{hostAvailableBytesV1:()=>number|undefined}).hostAvailableBytesV1()");
    body=replace(body,"cores:number;freeMegabytes:number}>;","cores:number;freeMegabytes?:number}>;");
    body=replace(body,'export const brokenSelfV1=(origin:string):BrokenSelfV1=>({origin,load:loadavg()[0]??0,cores:Math.max(1,cpus().length),freeMegabytes:Math.floor(availableBytes()/1048576)});',
      `export const brokenSelfV1=(origin:string):BrokenSelfV1=>{
 const available=availableBytes();
 return {origin,load:loadavg()[0]??0,cores:Math.max(1,cpus().length),...available===undefined?{}:{freeMegabytes:Math.floor(available/1048576)}};
};`);
    body=replace(body,'idle:false,availableMegabytes:self.freeMegabytes,why:','idle:false,...self.freeMegabytes===undefined?{}:{availableMegabytes:self.freeMegabytes},why:');
  }else{
    const line=" expect(brokenPeersV1(directory,NOW,{origin:\"g1-m99\",load:0,cores:8,freeMegabytes:5000}).find(peer=>peer.origin===\"g1-m99\")!.idle).toBe(false);";
    body=replace(body,line,line+`
 const unknown=brokenPeersV1(directory,NOW,{origin:"g1-m99",load:0,cores:8}).find(peer=>peer.origin==="g1-m99");
 expect(unknown).toEqual({origin:"g1-m99",ready:false,idle:false,why:"not-ready"});`);
  }
  parser.transformSync(body);
  outputs.push({path,live,after:hash(body),body});
}
const pending=mkdtempSync(target+"-");
for(const {path,live,body} of outputs){
  verified(path,live);
  const out=join(pending,"tree",path);mkdirSync(dirname(out),{recursive:true});writeFileSync(out,body);
}
const manifest=JSON.stringify(outputs.map(({path,live,after})=>[path,live,live,after]))+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,target);
console.log(JSON.stringify({manifest:hash(manifest),files:outputs.length,typescript:"parsed"}));
