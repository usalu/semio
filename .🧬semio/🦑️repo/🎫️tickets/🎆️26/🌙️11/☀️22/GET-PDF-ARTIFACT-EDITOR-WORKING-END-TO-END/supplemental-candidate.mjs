import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { lstat, readFile, realpath } from "node:fs/promises";
import { basename, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readStaticRelease } from "./static-release-authority.mjs";
import { publishVerifiedReceipt } from "./static-site-seal.mjs";

const journeys=[
  "startup-detail","responsive-open","find-long-run","crop-escape","text-drag-viewport",
  "picked-replace","png-strict","compare-source","compare-keyboard","compare-wide",
  "named-figure","named-figure-edit","accessibility-many-images","pdf-label-scope","page-label-carry",
];
const digest=value=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value);

export function makePlan(prefix) {
  if(!/^[a-z][a-z0-9-]{0,16}$/u.test(prefix??""))throw Error("Invalid supplemental prefix");
  return journeys.map((journey,index)=>({journey,script:journey+"-sealed.ts",output:prefix+"-"+String(index+1).padStart(2,"0")}));
}

function sameSite(value,expected) {
  return value?.sha256===expected.sha256&&value?.captureSha256===expected.captureSha256;
}

export async function runPlan(plan,identity,{vacant,start,receipt}) {
  if(!digest(identity?.sha256)||!digest(identity?.captureSha256)) throw Error("Missing candidate identity");
  if(!Array.isArray(plan)||!plan.length) throw Error("No supplemental browser journeys");
  for(const entry of plan) await vacant(entry);
  const groups=[];
  for(const entry of plan) {
    let code=null;
    try {
      code=await start(entry);
      const measured=await receipt(entry);
      const pass=code===0&&measured.terminal?.pass===true&&sameSite(measured.before,identity)&&sameSite(measured.after,identity);
      groups.push({journey:entry.journey,output:entry.output,pass,code,receiptSha256:measured.receiptSha256??null,
        reason:pass?"":code===0?"Invalid acceptance receipt or site identity":"Browser journey failed"});
    } catch(error) {
      groups.push({journey:entry.journey,output:entry.output,pass:false,code,receiptSha256:null,reason:String(error).slice(0,400)});
    }
  }
  return {pass:groups.every(entry=>entry.pass),groups};
}

/** 🧾️ Revalidates that all supplemental receipts still describe one present sealed candidate. */
export async function verifySupplemental(request,identity,record,readReceipt) {
  const plan=makePlan(request.prefix);
  if(!digest(identity?.sha256)||!digest(identity?.component)||!digest(identity?.captureSha256)||record?.schema!=="semio.pdf.pages-supplemental-acceptance/v1"||
      record.release!==request.release||record.site!==request.site||record.prefix!==request.prefix||record.pass!==true||
      record.siteSha256!==identity.sha256||record.componentSha256!==identity.component||record.captureSha256!==identity.captureSha256||
      !Array.isArray(record.groups)||record.groups.length!==plan.length)throw Error("Invalid supplemental release receipt");
  for(const [index,entry] of plan.entries()) {
    const group=record.groups[index];
    if(group?.journey!==entry.journey||group.output!==entry.output||group.pass!==true||group.code!==0||
        !digest(group.receiptSha256))throw Error("Invalid supplemental group: "+entry.journey);
    const evidence=await readReceipt(entry);
    if(evidence?.terminal?.pass!==true||evidence.receiptSha256!==group.receiptSha256||
        !sameSite(evidence.before,identity)||!sameSite(evidence.after,identity))throw Error("Changed supplemental evidence: "+entry.journey);
  }
  return record;
}

async function absent(path) {
  try { await lstat(path); } catch(error) { if(error.code==="ENOENT")return; throw error; }
  throw Error("Supplemental evidence already exists: "+basename(path));
}

async function regularJson(path) {
  const before=await lstat(path,{bigint:true});
  if(!before.isFile()||before.size>1024n*1024n)throw Error("Invalid supplemental receipt: "+basename(path));
  const bytes=await readFile(path),after=await lstat(path,{bigint:true});
  const stable=["dev","ino","mode","size","mtimeNs","ctimeNs"].every(key=>before[key]===after[key]);
  if(!stable||BigInt(bytes.length)!==after.size)throw Error("Changed supplemental receipt: "+basename(path));
  return {value:JSON.parse(bytes.toString("utf8")),digest:createHash("sha256").update(bytes).digest("hex")};
}

async function readGroupReceipt(generated,entry) {
  const directory=join(generated,entry.output);
  if(!(await lstat(directory)).isDirectory()||await realpath(directory)!==directory)throw Error("Invalid supplemental evidence directory");
  const [terminal,before,after]=await Promise.all(["terminal.json","seal-before.json","seal-after.json"].map(file=>regularJson(join(directory,file))));
  return {terminal:terminal.value,before:before.value,after:after.value,receiptSha256:terminal.digest};
}

function childExit(argv) {
  return new Promise((resolve,reject)=>{
    const child=spawn("repo",argv,{stdio:"inherit"});
    child.once("error",reject);
    child.once("exit",(code,signal)=>signal?reject(Error("Browser journey ended with "+signal)):resolve(code));
  });
}

if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url) {
  const [release,site,prefix,option,...extra]=process.argv.slice(2);
  if(!/^[a-z][a-z0-9-]{0,40}$/u.test(release??"")||!/^[a-z][a-z0-9-]{0,14}$/u.test(site??"")||
      (option&&!["--plan","--verify"].includes(option))||extra.length)throw Error("Usage: supplemental-candidate.mjs <capture> <site> <fresh-prefix> [--plan|--verify]");
  const plan=makePlan(prefix);
  if(option==="--plan") {
    console.log(JSON.stringify({release,site,plan},null,2));
  } else {
    const directory=fileURLToPath(new URL(".",import.meta.url));
    const generated=join(directory,"🗑️generated");
    if(!(await lstat(generated)).isDirectory()||await realpath(generated)!==join(await realpath(directory),"🗑️generated")) {
      throw Error("Expected physical generated directory");
    }
    const candidate=join(generated,site);
    if(!(await lstat(candidate)).isDirectory()||await realpath(candidate)!==candidate)throw Error("Expected physical sealed site");
    const paths={site:candidate,capture:join(generated,release+".json"),proof:join(generated,release+"-coreproof.json"),seal:join(generated,release+"-site-seal.json")};
    const output=join(generated,release+"-"+prefix+"-supplemental.json");
    const identity=await readStaticRelease(paths);
    if(option==="--verify") {
      const stored=await regularJson(output);
      const record=await verifySupplemental({release,site,prefix},identity,stored.value,entry=>readGroupReceipt(generated,entry));
      const final=await readStaticRelease(paths);
      if(!sameSite(final,identity)||final.component!==identity.component||(await regularJson(output)).digest!==stored.digest) {
        throw Error("Candidate or report changed during supplemental verification");
      }
      console.log(JSON.stringify({output:basename(output),verified:true,...record},null,2));
    } else {
      await absent(output);
      const result=await runPlan(plan,identity,{
        vacant:entry=>absent(join(generated,entry.output)),
        start:entry=>{
          console.log("Supplemental PDF browser check "+entry.journey);
          return childExit(["tools","exec","--light","bun","--",join(directory,entry.script),candidate,paths.seal,entry.output]);
        },
        receipt:entry=>readGroupReceipt(generated,entry),
      });
      const final=await readStaticRelease(paths);
      if(!sameSite(final,identity)||final.component!==identity.component)throw Error("Candidate changed during supplemental browser checks");
      const record={schema:"semio.pdf.pages-supplemental-acceptance/v1",release,site,prefix,
        captureSha256:identity.captureSha256,componentSha256:identity.component,siteSha256:identity.sha256,...result};
      await publishVerifiedReceipt(output,record);
      console.log(JSON.stringify({output:basename(output),...record},null,2));
      if(!record.pass)process.exitCode=1;
    }
  }
}