import {Database} from "bun:sqlite";
import {existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {createHash} from "node:crypto";
import fixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/📓️tex/🏃️execution/🧪️tests/🔣️.json" with {type:"json"};

const [native,retained,area] = process.argv.slice(2);
if (!native || !retained || !area) throw Error("Expected both public frontends and owned fixture directory");
const root=join(area,"src");
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_SOURCE_SNAPSHOT_MODE:"off"};
function put(path:string,text:string){ mkdirSync(dirname(path),{recursive:true}); writeFileSync(path,text); }
const db=new Database(":memory:");
const stats=db.query("select sum(value) ran, count(*)-sum(value) hit from json_each(?1)");
const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
type Row={id:string;key:string;status:string;cutoff:boolean;milliseconds:number;diagnostics:string};
type Result={units:Row[];ran:number;hit:number;cutoff:number;failed:number;blocked:number;cancelled:boolean};
async function run(binary:string,label:string,store:string,name:string){
  const report=join(area,label,name+".json"), log=join(area,label,name+".log"), began=performance.now();
  const child=Bun.spawn([binary,"units","run","--for=tex","--root",root,"--only",fixture.documents[1]!,"--concurrency=2","--receipts",store,"--file",report,"--json"],
    {env:{...env,SEMIO_TOOL_REPO:binary},stdout:"pipe",stderr:"pipe",timeout:240000});
  const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
  put(log,stderr);
  if(code!==0||(binary===native)!==stderr.includes("units.native-tex-run.served")) throw Error(stdout+"\n"+stderr.slice(-6000));
  const result=JSON.parse(stdout) as Result;
  if(stdout.trim()!==readFileSync(report,"utf8")) throw Error("Public report file disagrees with stdout");
  if(result.failed||result.blocked||result.cancelled||JSON.stringify(result.units.map(row=>row.id))!==JSON.stringify(fixture.documents)) throw Error(stdout);
  if(result.ran===0&&stderr.includes("units.native-tex-exec.registered-tool")) throw Error("A settled hit launched the compiler");
  console.log(JSON.stringify({label,name,ms:Math.round(performance.now()-began),...result,units:result.units.map(({milliseconds,...row})=>row)}));
  return result;
}
const receipts=(store:string)=>readdirSync(store,{recursive:true}).map(String).filter(path=>path.endsWith(".json")).sort().map(path=>{
  const row=JSON.parse(readFileSync(join(store,path),"utf8"));
  delete row.milliseconds;
  if(row.artifact!==undefined && digest("polyglot-tex-aux-v1\n"+row.artifact)!==row.interface) throw Error("Receipt does not bind its auxiliary bytes");
  return [path,Object.entries(row).sort()] as const;
});
const stores=[join(area,"native","store"),join(area,"retained","store")];
const last=[[] as string[],[] as string[]];
for(const [name,text] of Object.entries(fixture.files))put(join(root,name),text);
put(join(root,"notes/base.aux"),"workspace sentinel");
put(join(root,"spare.tex"),"\\documentclass{article}\n\\begin{document}\nUnselected.\n\\end{document}\n");
let base=fixture.files["notes/base.tex"];
for(const row of fixture.runCases){
  if(row.edit){base=base.replace(row.edit[0]!,row.edit[1]!);put(join(root,"notes/base.tex"),base);}
  const oracle=stats.get(JSON.stringify(row.changed)) as {ran:number;hit:number};
  const results=[];
  for(const [index,binary] of [native,retained].entries()){
    const result=await run(binary,index===0?"native":"retained",stores[index]!,row.name);
    if(result.ran!==oracle.ran||result.hit!==oracle.hit||result.cutoff!==row.cutoff) throw Error("Unexpected cache stats for "+row.name);
    const previous=last[index]!;
    if(previous.length&&result.units.some((unit,i)=>(unit.key!==previous[i])!==row.changed[i])) throw Error("Wrong key invalidation");
    last[index]=result.units.map(unit=>unit.key);
    results.push(result.units.map(({milliseconds,...unit})=>unit));
  }
  if(JSON.stringify(results[0])!==JSON.stringify(results[1]))throw Error("Cross-engine result mismatch");
  if(JSON.stringify(receipts(stores[0]!))!==JSON.stringify(receipts(stores[1]!)))throw Error("Cross-engine receipt mismatch");
}
for(const [index,binary] of [native,retained].entries()){
  const result=await run(binary,index===0?"native":"retained",stores[1-index]!,"cross");
  if(result.ran!==0||result.hit!==2)throw Error("Cross-engine reuse missed");
}
const key=last[0]![0]!,receipt=join(stores[0]!,"receipts",key.slice(0,2),key+".json");
const corrupt=JSON.parse(readFileSync(receipt,"utf8"));
corrupt.artifact="\\newlabel{fake}{{0}{0}}";
put(receipt,JSON.stringify(corrupt));
const repaired=await run(native,"native",stores[0]!,"repair");
if(repaired.ran!==1||repaired.hit!==1||JSON.stringify(receipts(stores[0]!))!==JSON.stringify(receipts(stores[1]!)))throw Error("Wrong auxiliary repair");
if(readFileSync(join(root,"notes/base.aux"),"utf8")!=="workspace sentinel"||existsSync(join(root,"notes/ref.aux")))throw Error("Staging affected the source workspace");
console.log("PASS admitted TeX cold, warm, interface cutoff, cross-engine replay and corrupt auxiliary repair");

const track=process.argv[5]??native;
const trackedRoot=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/KIND-ONLY-BASENAMES-ACROSS-THE-TAXONOMY-TREE/📋️latex-binding-controls/🗃️native-binding-source/🕸️graph");
const trackedSource=["underscore-control.tex","audit-underscore.sty","_.tex"];
const original=trackedSource.map(path=>digest(readFileSync(join(trackedRoot,path),"utf8")));
async function tracked(binary:string,warm:boolean,store:string){
  const voice=warm?"de":"en";
  const start=performance.now(), child=Bun.spawn([binary,"units","run","--for=tex","--root",trackedRoot,"--only","tex:underscore-control","--receipts",store,"--lang",voice,"--json"],
    {env:{...env,SEMIO_TOOL_REPO:binary},stdout:"pipe",stderr:"pipe",timeout:240000});
  const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
  put(join(area,(binary===track?"native":"retained"),warm?"tracked-warm.log":"tracked-cold.log"),stderr);
  if(code!==0||(binary===track)!==stderr.includes("units.native-tex-run.served")) throw Error(stdout+"\n"+stderr.slice(-6000));
  const result=JSON.parse(stdout) as Result;
  if(result.units.length!==1||result.units[0]?.id!=="tex:underscore-control"||result.failed||result.blocked||
     (warm?(result.hit!==1||result.ran!==0):(result.ran!==1||result.hit!==0))) throw Error(stdout);
  console.log(JSON.stringify({tracked:binary===track?"native":"retained",warm,milliseconds:Math.round(performance.now()-start),...result}));
}
const trackedStores=[join(area,"native","tracked"),join(area,"retained","tracked")];
for(const [index,binary]of [track,retained].entries()){
  await tracked(binary,false,trackedStores[index]!);
  await tracked(binary,true,trackedStores[index]!);
}
if(JSON.stringify(receipts(trackedStores[0]!))!==JSON.stringify(receipts(trackedStores[1]!)))throw Error("Tracked parity mismatch");
if(trackedSource.some((path,i)=>digest(readFileSync(join(trackedRoot,path),"utf8"))!==original[i]))throw Error("Tracked source was changed");
console.log("PASS public checked-in document cold and warm, including its transitive local package input");
