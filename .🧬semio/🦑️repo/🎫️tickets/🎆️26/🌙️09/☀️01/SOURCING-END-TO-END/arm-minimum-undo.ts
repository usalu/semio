import { strict as assert } from "node:assert";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { sourcingAcceptanceCutV1, sourcingIngressManifestMatchesV1, withSourcingAcceptanceSourceV1 } from "./sourcing-acceptance-source.ts";
import { parseBrowserReceipt } from "./supervised-launch.ts";

const [attemptName,outputName,launchName,...extra]=process.argv.slice(2);
assert.ok(extra.length===0&&/^a-r[1-9][0-9]*$/u.test(attemptName??"")&&/^minimum-availability-undo-cf(?:-[1-9][0-9]*)?$/u.test(outputName??"")&&/^sourcing-dev-settled-[1-9][0-9]*$/u.test(launchName??""));
const root=process.cwd(),generated=join(import.meta.dir,"🗑️generated"),attempt=join(generated,attemptName),out=join(generated,outputName);
const {supervisor:supervisorPid,root:launcherPid,sourceCutDigest:digest}=JSON.parse(await readFile(join(generated,launchName+".launch.json"),"utf8"));
assert.ok(Number.isSafeInteger(supervisorPid)&&Number.isSafeInteger(launcherPid)&&supervisorPid>1&&launcherPid>1&&typeof digest==="string");
const cut=sourcingAcceptanceCutV1(digest)!;
const activation=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation"), {listServeInstancesV1,readServeInstanceLeaseV1,serveInstanceLayoutV1}=await import(join(activation,"🪪️instance/🟦️.ts")),{readActivationReceipt}=await import(join(activation,"🟦️.ts")),{systemAncestryV1}=await import(join(root,"🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
const chain=(pid:number)=>systemAncestryV1(process.platform,pid,32);
const ownerChain=chain(launcherPid);
const supervisor=ownerChain.find(row=>row.pid===supervisorPid)?.started,launcher=ownerChain[0]?.started;
assert.ok(supervisor&&launcher&&ownerChain[0]?.pid===launcherPid);
const assertOwned=(rows:ReturnType<typeof chain>)=>{
 assert.equal(rows.find(row=>row.pid===supervisorPid)?.started,supervisor);
 assert.equal(rows.find(row=>row.pid===launcherPid)?.started,launcher);
};
await mkdir(out,{recursive:true}); console.log(`armed ${process.pid}`);
try { await withSourcingAcceptanceSourceV1(root,cut,async({ingressFile,ingressSha256})=>{
 const deadline=Date.now()+12*60*60*1000;let terminal:any;
 while(Date.now()<deadline){assertOwned(chain(launcherPid));if(existsSync(join(attempt,"complete.json"))){terminal=JSON.parse(await readFile(join(attempt,"complete.json"),"utf8"));break;}if(existsSync(join(attempt,"failure.json"))){const f=JSON.parse(await readFile(join(attempt,"failure.json"),"utf8"));if(f.stage!=="journeys")throw Error("supervised acceptance failed before journeys");terminal=f;break;}await Bun.sleep(2000);}
 assert.ok(terminal,"supervised acceptance timed out");const browser=parseBrowserReceipt(await readFile(join(attempt,"browser.json"),"utf8"));const rows=listServeInstancesV1(root,"prototype",undefined,cut).filter((x:any)=>x.variant==="sourcing"&&x.state==="serving"&&chain(x.pid).some((a:any)=>a.pid===launcherPid));assert.equal(rows.length,1);const lease=rows[0],layout=serveInstanceLayoutV1(root,lease.owner,"sourcing","prototype",cut),receipt=readActivationReceipt(layout.activation),leaseChain=chain(lease.pid),pidBirth=leaseChain[0]?.started;assert.ok(pidBirth&&leaseChain[0]?.pid===lease.pid);assertOwned(leaseChain);assert.equal(browser.url,lease.origin+"/");assert.ok(browser.outcomes.length>=2&&browser.outcomes.every((x:any)=>x.ready));assert.equal(receipt.plugins.find((x:any)=>x.pluginId==="sourcing")?.artifactSha256,browser.activated.find((x:any)=>x.pluginId==="sourcing")?.artifactSha256);assert.ok(sourcingIngressManifestMatchesV1(JSON.parse(await readFile(join(layout.modules,"🪵️sourcing","🧾️sources.json"),"utf8")),ingressSha256));
 const stable=async()=>{const rows=chain(lease.pid);assertOwned(rows);assert.equal(rows[0]?.pid,lease.pid);assert.equal(rows[0]?.started,pidBirth);assert.deepEqual(readServeInstanceLeaseV1(layout),lease);assert.deepEqual(readActivationReceipt(layout.activation),receipt);assert.equal(createHash("sha256").update(readFileSync(ingressFile)).digest("hex"),ingressSha256);assert.equal((await fetch(lease.origin+"/",{signal:AbortSignal.timeout(5000),redirect:"error"})).status,200);};await stable();
 const child=spawn("repo",["capacity","run","--memory=3072","--cpu=2","--",process.execPath,join(generated,"minimum-availability-undo-only/probe.ts"),"en"],{cwd:root,env:{...process.env,SOURCING_URL:lease.origin+"/",JOURNEY_ARTIFACTS:out},stdio:["ignore","pipe","pipe"]});const chunks:Buffer[]=[];child.stdout.on("data",x=>chunks.push(Buffer.from(x)));child.stderr.on("data",x=>chunks.push(Buffer.from(x)));const code=await new Promise<number|null>((resolve,reject)=>{child.on("error",reject);child.on("close",resolve)});await writeFile(join(out,"probe.log"),Buffer.concat(chunks));await stable();await writeFile(join(out,"result.json"),JSON.stringify({code,cut:digest,owner:lease.owner,pid:lease.pid,startedAtMs:lease.startedAtMs,ingressSha256,terminal:terminal.stage??"complete"})+"\n");if(code!==0)throw Error(`probe exited ${code}`);
 }); }catch(error){await writeFile(join(out,"failure.json"),JSON.stringify({error:String(error)})+"\n");process.exitCode=1;}
