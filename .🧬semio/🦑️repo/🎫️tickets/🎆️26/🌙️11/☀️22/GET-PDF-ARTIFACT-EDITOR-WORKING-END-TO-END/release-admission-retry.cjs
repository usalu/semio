const { lstat, readFile } = require("node:fs/promises");
const { isAbsolute, join, resolve } = require("node:path");
const { candidateBuildRun } = require("./candidate-build-run.cjs");

const fields=["dev","ino","mode","size","mtimeNs","ctimeNs"];
const same=(a,b)=>fields.every(key=>a[key]===b[key]);

async function stable(file,limit) {
  const before=await lstat(file,{bigint:true});
  if(!before.isFile()||before.size>BigInt(limit))throw Error("untrusted file");
  const content=await readFile(file),after=await lstat(file,{bigint:true});
  if(!after.isFile()||!same(before,after)||BigInt(content.length)!==after.size)throw Error("changed file");
  return {file,before,content:content.toString("utf8")};
}

async function absent(file) {
  try { await lstat(file); return false; }
  catch(error) { if(error.code==="ENOENT")return true;throw error; }
}

/** 🧭️ Classifies only an exact terminal pre-compiler memory refusal; never schedules a retry. */
async function classifyCandidate({stateDirectory,generated,log,release,site}) {
  const deny=reason=>({retryable:false,reason});
  try {
    if(!isAbsolute(stateDirectory??"")||!isAbsolute(generated??"")||!isAbsolute(log??"")||
       !/^[a-z][a-z0-9-]{0,40}$/u.test(release??"")||!/^[a-z][a-z0-9-]{0,14}$/u.test(site??"")||
       resolve(log)!==join(resolve(generated),release+"-run.log"))return deny("identity");
    if(!(await lstat(generated)).isDirectory())return deny("provenance");
    const observed=candidateBuildRun({stateDirectory,log,release,site})(), rejected=observed?.exitCode===1;
    if(!rejected)return deny("terminal");
    const runDirectory=join(stateDirectory,"f","runs",observed.id);
    const files=await Promise.all([
      stable(log,1024*1024),stable(join(runDirectory,"run.json"),8192),
      stable(join(runDirectory,"output.log"),1024*1024),
      stable(join(generated,release+"-owner-live-pre.json"),1024*1024),
    ]);
    const [ticketLog,recordFile,outputFile,snapshotFile]=files,record=JSON.parse(recordFile.content),snapshot=JSON.parse(snapshotFile.content);
    if(record.version!==1||record.id!==observed.id||record.state!=="failed"||record.exitCode!==1||
       !Number.isSafeInteger(record.finishedAtMs)||record.finishedAtMs<=0||
       !Array.isArray(record.result)||!record.result.includes("Error: Release step failed: repo (2)")||
       snapshot.schema!=="semio.pdf.owner-snapshot/v1"||!snapshot.graph||typeof snapshot.graph.variant!=="object")return deny("provenance");
    const output=outputFile.content, lines=output.split(/\r?\n/u),snapshotLine="snapshot written: "+join(generated,release+"-owner-live-pre.json");
    const snapshots=lines.filter(line=>line===snapshotLine);
    const submissions=lines.filter(line=>/^Submitting the exact release through normal host admission with \d+ MiB carried$/u.test(line));
    const capacity=lines.filter(line=>line.startsWith("Capacity execution failed / Kapazitätsausführung fehlgeschlagen:"));
    if(snapshots.length!==1||submissions.length!==1||capacity.length!==1||
       lines.indexOf(snapshotLine)>=lines.indexOf(submissions[0])||lines.indexOf(submissions[0])>=lines.indexOf(capacity[0])||
       !lines.includes("Error: Release step failed: repo (2)"))return deny("provenance");
    const capacityIndex=lines.indexOf(capacity[0]);
    const bootstrap=/^\[capacity\] admitted command: 1 job\(s\), 512 MB reserved(?: \(.*\))?$/u;
    const bootstrapIndex=lines.findIndex(line=>bootstrap.test(line));
    const acceptedBefore=(line,index)=>line===""||line===snapshotLine||line===submissions[0]||
      (bootstrapIndex>lines.indexOf(submissions[0])&&index===bootstrapIndex+1&&/^Read [1-9]\d{0,8} inputs$/u.test(line))||
      line.startsWith("Waiting to submit the release {")||line==="Waiting for full reservation."||
      line==="Waiting for capacity ledger."||line==="Waiting for fresh host measurement."||line==="Waiting for host recovery."||
      line.startsWith("[capacity] waiting ")||bootstrap.test(line);
    const acceptedAfter=line=>line===""||/build-poc-release-lean\.cjs:\d+$/u.test(line)||
      line.trimStart().startsWith('if (result.status !== 0) throw Error("Release step failed: "')||
      line.trim()==="^"||line==="Error: Release step failed: repo (2)"||
      line.trimStart().startsWith("at ")||/^Node\.js v\d+(?:\.\d+)+$/u.test(line);
    const admissions=lines.filter(line=>line.startsWith("[capacity] admitted command:")).length;
    if(lines.slice(0,capacityIndex).some((line,index)=>!acceptedBefore(line,index))||
       lines.slice(capacityIndex+1).some(line=>!acceptedAfter(line))||
       admissions>1)return deny("unrecognized-lifecycle");
    const requested=Number(/with (\d+) MiB carried$/u.exec(submissions[0])?.[1]);
    const refusal=/command needs at least (\d+) MB of free memory, but even if every run of ours ended this machine could give out only (\d+) MB above its (\d+) MB floor .*and that did not change for (\d+) s, so waiting longer cannot help\./u.exec(capacity[0]);
    const refusedMiB=Number(refusal?.[1]);
    const bootstrapRefusal=refusedMiB===512&&admissions===0;
    const releaseRefusal=refusedMiB===requested&&admissions===1&&bootstrapIndex>lines.indexOf(submissions[0])&&bootstrapIndex<capacityIndex;
    if(![1792,2304,2560,4096,5632,6144].includes(requested)||!refusal||!(bootstrapRefusal||releaseRefusal)||
       Number(refusal[2])>=refusedMiB||Number(refusal[3])<=0||Number(refusal[4])<=0)return deny("capacity");
    if(lines.some(line=>new RegExp("^\\[capacity\\] admitted command:.*\\b"+requested+" MB reserved\\b","u").test(line)||
       /^\s*(?:Compiling|Checking|Finished|Running\s+.*cargo)\b/u.test(line)||
       /^(?:Release assembly starting|Stage component|Cargo capture failed|Release step failed: (?!repo \(2\))|error(?:\[|:)|Error: (?!Release step failed: repo \(2\)$))/u.test(line)))return deny("started");
    const products=[join(generated,release+".json"),join(generated,site),join(generated,release+"-coreproof.json"),join(generated,release+"-site-seal.json")];
    if(!(await Promise.all(products.map(absent))).every(Boolean))return deny("artifact");
    for(const file of files)if(!same(file.before,await lstat(file.file,{bigint:true})))return deny("changed");
    if(!(await Promise.all(products.map(absent))).every(Boolean))return deny("artifact");
    const again=candidateBuildRun({stateDirectory,log,release,site})();
    if(again?.id!==observed.id||again.exitCode!==1)return deny("changed");
    return {retryable:true,reason:"pre-compiler-memory-refusal",id:observed.id,requestedMiB:refusedMiB,reachableMiB:Number(refusal[2])};
  }catch{return deny("missing-or-invalid-provenance");}
}
module.exports={classifyCandidate};
