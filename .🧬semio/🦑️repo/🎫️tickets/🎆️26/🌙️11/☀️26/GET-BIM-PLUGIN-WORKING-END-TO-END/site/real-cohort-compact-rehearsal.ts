import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, mkdir, mkdtemp, rm, symlink, unlink } from "node:fs/promises";
import { join, resolve } from "node:path";
import { createServer } from "node:net";
import { spawn } from "node:child_process";
import { writeCandidate } from "./compact-candidate.mjs";
import { sitePromotionReceiptTextV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const generated=resolve(import.meta.dir,"../🗑️generated"), baselinePath=join(generated,"pages-resume-baseline-1229.json"), baselinePin="f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a";
const hash=(x:Uint8Array)=>createHash("sha256").update(x).digest("hex"), baselineBytes=await readFile(baselinePath); assert.equal(hash(baselineBytes),baselinePin); const baseline=JSON.parse(baselineBytes.toString());
await mkdir(generated,{recursive:true});const work=await mkdtemp(join(generated,"real-cohort-")),candidate=work+"-c",link=join(work,"active");let child:any;const results=[];
try {
 const input=[{path:"index.html",source:Buffer.from("synthetic new page")},{path:"new.hash/app.js",source:Buffer.from("synthetic asset")}];const rows=input.map(({path,source})=>({path,bytes:source.length,sha256:hash(source)})).sort((a,b)=>a.path<b.path?-1:1);const seal=Buffer.from(sitePromotionReceiptTextV1(rows)),pin=hash(seal);await writeCandidate(candidate,input,{seal});
 for(const cohort of ["committed","current"]){
  const old=cohort==="committed"?"/Users/ueli/.sbct/pubtest":"/Users/ueli/Documents/bim.semio-tech.com", trees=baseline[cohort+"Trees"], other=baseline[(cohort==="committed"?"current":"committed")+"Trees"];
  const row=baseline.files.find((r:any)=>trees.some((t:string)=>r.path.startsWith(t+"/"))&&r.bytes>=16); const foreign=baseline.files.find((r:any)=>other.some((t:string)=>r.path.startsWith(t+"/"))&&!trees.some((t:string)=>r.path.startsWith(t+"/")));assert.ok(row&&foreign);
  const expected=(await readFile(join(old,row.path))).subarray(0,16);await symlink(old,link);
  const probe=createServer();await new Promise<void>(ok=>probe.listen(0,"127.0.0.1",ok));const port=(probe.address() as any).port;await new Promise<void>(ok=>probe.close(()=>ok()));
  child=spawn(process.execPath,[join(import.meta.dir,"pages-server.mjs"),link,String(port),join(work,cohort+".log"),"0","0","600",old,candidate,baselinePath,baselinePin,cohort,pin],{stdio:["ignore","pipe","pipe"]});
  let errors="";child.stderr.on("data",(b:any)=>errors+=b);await new Promise<void>((ok,fail)=>{let text="";const timer=setTimeout(()=>fail(Error("startup timeout "+errors)),45000);child.stdout.on("data",(b:any)=>{text+=b;if(text.includes("pages ")){clearTimeout(timer);ok();}});child.once("exit",(code:any)=>{clearTimeout(timer);fail(Error("host exit "+code+" "+errors));});child.once("error",fail);});
  const origin=`http://127.0.0.1:${port}`, path="/"+row.path.split("/").map(encodeURIComponent).join("/");
  async function check(){const r=await fetch(origin+path,{headers:{range:"bytes=0-15"}});assert.equal(r.status,206);assert.equal(r.headers.get("content-range"),`bytes 0-15/${row.bytes}`);assert.deepEqual(Buffer.from(await r.arrayBuffer()),expected);}
  await check();await unlink(link);await symlink(candidate,link);await check();assert.equal(await (await fetch(origin+"/")).text(),"synthetic new page");assert.equal((await fetch(origin+"/"+foreign.path.split("/").map(encodeURIComponent).join("/"))).status,404);assert.equal((await fetch(origin+"/.git/config")).status,404);
  results.push({cohort,path:row.path,assetSha256:row.sha256,bytes:row.bytes,first16:expected.toString("hex"),status:206,foreign:foreign.path});child.kill();await new Promise(ok=>child.once("exit",ok));child=undefined;await unlink(link);
 }
 console.log(JSON.stringify({version:1,baselinePin,candidateSealSha256:pin,results}));
} finally {if(child&&child.exitCode===null){child.kill();await new Promise(ok=>child.once("exit",ok));}await rm(work,{recursive:true,force:true});await rm(candidate,{recursive:true,force:true});}
