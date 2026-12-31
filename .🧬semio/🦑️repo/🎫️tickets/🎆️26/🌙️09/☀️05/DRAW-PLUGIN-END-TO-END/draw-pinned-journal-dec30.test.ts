import assert from "node:assert/strict";
import {execFile} from "node:child_process";
import {promisify} from "node:util";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {test} from "bun:test";
import rows from "./draw-pinned-journal-dec30.json" with {type:"json"};
import {parseSitePromoteArgsV1,promoteSiteV1,SITE_MANIFEST} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const manifest="semio-release.json";
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const text=(name:string|undefined)=>JSON.stringify(rows[name as "baseline"|"candidate"|"foreign"]);
const generated=resolve(import.meta.dir,"🗑️generated");
const expected=digest(text("baseline"));
const run=promisify(execFile);
const publisher="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts";
const page="<html><body>accepted page</body></html>";

for(const row of rows.cases)test(row.name,async()=>{
 await mkdir(generated,{recursive:true});
 const root=await mkdtemp(join(generated,"j-"));
 const destination=join(root,"pages"),candidate=join(root,"candidate"),work=destination+".publishing";
 const write=async(path:string,bytes:string)=>{await mkdir(dirname(path),{recursive:true});await writeFile(path,bytes);};
 const file=(path:string,bytes:string)=>({path,bytes:Buffer.byteLength(bytes),sha256:digest(bytes)});
 try{
  if(row.current)await write(join(destination,manifest),text(row.current));
  await write(join(destination,"CNAME"),"draw.example.invalid");
  const receipt=JSON.stringify({version:1,files:[file("index.html",page),file(manifest,text("candidate"))]});
  await write(join(candidate,"index.html"),page);
  await write(join(candidate,manifest),text("candidate"));
  await write(join(candidate,SITE_MANIFEST),receipt);
  await write(join(destination,SITE_MANIFEST),JSON.stringify({version:1,files:[file(manifest,text(row.journal?"baseline":row.current))]}));
  if(row.journal){
   await write(join(work,".semio-installation"),"semio-static-site-installation-v1"+String.fromCharCode(10));
   await write(join(work,"journal.json"),JSON.stringify({remove:[manifest],add:[manifest]}));
   if(row.incoming)await write(join(work,"new",manifest),text(row.incoming));
   if(row.backup)await write(join(work,"old",manifest),text(row.backup));
  }
  const request={candidate,receiptSha256:digest(receipt),destination,previousManifestSha256:expected};
  const activate=()=>row.viaCli
   ?run("repo",["tools","exec","--light","bun","--",publisher,"promote","--candidate",candidate,"--receipt-sha256",request.receiptSha256,"--destination",destination,"--previous-manifest-sha256",expected],{timeout:20000})
   :promoteSiteV1(request);

  if(row.refuse){
   await assert.rejects(activate(),/pinned|baseline|journal/i);
   assert.equal(await readFile(join(destination,manifest),"utf8"),text(row.current));
   if(row.journal)await readFile(join(work,"journal.json"));
  }else{
   await activate();
   assert.equal(await readFile(join(destination,manifest),"utf8"),text("candidate"));
   assert.equal(await readFile(join(destination,"index.html"),"utf8"),page);
   await assert.rejects(readFile(join(work,"journal.json")));
  }
  assert.equal(await readFile(join(destination,"CNAME"),"utf8"),"draw.example.invalid");
 }finally{await rm(root,{recursive:true,force:true});}
});

test("promotion CLI admits a lowercase manifest pin",()=>{
 const args=["--candidate","candidate","--receipt-sha256","a".repeat(64),"--destination","pages","--previous-manifest-sha256",expected];
 assert.equal(parseSitePromoteArgsV1(args).previousManifestSha256,expected);
 assert.throws(()=>parseSitePromoteArgsV1([...args.slice(0,-1),"invalid"]));
});
