import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const root=import.meta.dir,generated=join(root,"🗑️generated");
mkdirSync(generated,{recursive:true});
const fixture=mkdtempSync(join(generated,"receipt-")),pages=".cache/b/p/m/play/release/pages",receipt=join(fixture,"receipt.json");
const sha=(input:string)=>createHash("sha256").update(input).digest("hex");
const entries:Array<{path:string;kind:string;bytes:number;files:number;sha256:string}>=[];
const stage=(name:string,basename:string,content:string)=>{
 const path=`${pages}/${name}`,directory=join(fixture,path),files={".semio-artifact.json":"{}",[basename]:content};
 mkdirSync(directory,{recursive:true});
 let inventory="",bytes=0;
 for(const [file,value] of Object.entries(files).sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b)))){
  writeFileSync(join(directory,file),value);
  inventory+=`${file}\n${Buffer.byteLength(value)}\n${sha(value)}\n`;
  bytes+=Buffer.byteLength(value);
 }
 entries.push({path,kind:"directory",bytes,files:2,sha256:sha(inventory)});
};
const verify=(workspace:string, ...options:string[])=>spawnSync("python3",[join(root,"verify-play-receipt.py"),workspace,receipt,...options],{encoding:"utf8"});
try{
 const members=["play","map","media","modules"].map(family=>{
  const manifest=JSON.stringify({family,mode:"release",files:[]});
  stage(family,"🧾️page.json",manifest);
  return {family,manifestSha256:sha(manifest)};
 });
 const cohort=JSON.stringify({version:1,mode:"release",pages:members});
 stage("cohort","🔣️cohort.json",cohort);
 writeFileSync(receipt,JSON.stringify({version:1,project:"@semio-tech/semio-tech-play",target:"build",entries,links:[]}));
 const result=verify(fixture),external=verify(root,"--machine-state",join(fixture,".cache"));
 if(result.status!==0||external.status!==0||result.stdout.trim()!==sha(cohort)||external.stdout!==result.stdout)throw Error(result.stderr||external.stderr||"Cohort digest differs");
 writeFileSync(join(fixture,pages,"play/.semio-artifact.json"),"tampered");
 const bad=verify(root,"--machine-state",join(fixture,".cache"));
 if(bad.status===0||!bad.stderr.includes("Receipt mismatch: play"))throw Error("Tampered artifact was accepted");
}finally{rmSync(fixture,{recursive:true,force:true});}
console.log("Independent Node fixture and Python receipt verifier agree");
