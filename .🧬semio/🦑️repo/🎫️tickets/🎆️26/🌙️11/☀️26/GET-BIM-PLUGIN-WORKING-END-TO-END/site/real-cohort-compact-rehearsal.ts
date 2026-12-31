import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, mkdir, mkdtemp, rm, symlink, unlink } from "node:fs/promises";
import { join, resolve } from "node:path";
import { startUpgradeHostV1, stopUpgradeHostV1 } from "./upgrade.mjs";
import { bimPagesDestinationV1 } from "../bim-pages-destination.ts";
import { writeCandidate } from "./compact-candidate.mjs";
import { sitePromotionReceiptTextV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const generated=resolve(import.meta.dir,"../🗑️generated");
const {baseline:baselinePath,baselinePin,checkout}=bimPagesDestinationV1(generated);
const hash=(x:Uint8Array)=>createHash("sha256").update(x).digest("hex"), baselineBytes=await readFile(baselinePath); assert.equal(hash(baselineBytes),baselinePin); const baseline=JSON.parse(baselineBytes.toString());
await mkdir(generated,{recursive:true});const work=await mkdtemp(join(generated,"real-cohort-")),candidate=work+"-c",link=join(work,"active");let host:Awaited<ReturnType<typeof startUpgradeHostV1>>|undefined;const results=[];
try {
 const input=[{path:"index.html",source:Buffer.from("synthetic new page")},{path:"new.hash/app.js",source:Buffer.from("synthetic asset")}];const rows=input.map(({path,source})=>({path,bytes:source.length,sha256:hash(source)})).sort((a,b)=>a.path<b.path?-1:1);const seal=Buffer.from(sitePromotionReceiptTextV1(rows)),pin=hash(seal);await writeCandidate(candidate,input,{seal});
 for(const cohort of ["committed","current"]){
  const old=cohort==="committed"?"/Users/ueli/.sbct/pubtest":checkout, trees=baseline[cohort+"Trees"], other=baseline[(cohort==="committed"?"current":"committed")+"Trees"];
  const row=baseline.files.find((r:any)=>trees.some((t:string)=>r.path.startsWith(t+"/"))&&r.bytes>=16); const foreign=baseline.files.find((r:any)=>other.some((t:string)=>r.path.startsWith(t+"/"))&&!trees.some((t:string)=>r.path.startsWith(t+"/")));assert.ok(row&&foreign);
  const expected=(await readFile(join(old,row.path))).subarray(0,16);await symlink(old,link);
  host=await startUpgradeHostV1(join(import.meta.dir,"pages-server.mjs"),[link,"0",join(work,cohort+".log"),"0","0","600",old,candidate,baselinePath,baselinePin,cohort,pin],
    {timeout:45_000,env:{...process.env,SEMIO_UPGRADE_STRICT:"1"}});
  const origin=new URL(host.url).origin, path="/"+row.path.split("/").map(encodeURIComponent).join("/");
  async function check(){const r=await fetch(origin+path,{headers:{range:"bytes=0-15"}});assert.equal(r.status,206);assert.equal(r.headers.get("content-range"),`bytes 0-15/${row.bytes}`);assert.deepEqual(Buffer.from(await r.arrayBuffer()),expected);}
  await check();
  for(const name of ["index.html","release.json","storage-worker.js"]) {
   const response=await fetch(origin+"/"+name); assert.equal(response.status,200);
   assert.deepEqual(Buffer.from(await response.arrayBuffer()),await readFile(join(old,name)));
  }
  await unlink(link);await symlink(candidate,link);await check();assert.equal(await (await fetch(origin+"/")).text(),"synthetic new page");assert.equal((await fetch(origin+"/"+foreign.path.split("/").map(encodeURIComponent).join("/"))).status,404);assert.equal((await fetch(origin+"/.git/config")).status,404);
  results.push({cohort,path:row.path,assetSha256:row.sha256,bytes:row.bytes,first16:expected.toString("hex"),status:206,foreign:foreign.path});await stopUpgradeHostV1(host);host=undefined;await unlink(link);
 }
 console.log(JSON.stringify({version:1,baselinePin,candidateSealSha256:pin,results}));
} finally {if(host)await stopUpgradeHostV1(host);await rm(work,{recursive:true,force:true});await rm(candidate,{recursive:true,force:true});}
