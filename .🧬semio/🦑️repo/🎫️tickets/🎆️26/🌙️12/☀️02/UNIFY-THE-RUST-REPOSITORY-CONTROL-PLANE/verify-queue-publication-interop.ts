import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, readFile, readdir, rm, stat } from "node:fs/promises";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { Database } from "bun:sqlite";

const workspace = process.cwd();
const ticket = resolve(import.meta.dir);
const generated = join(ticket, "🗑️generated");
const binary = process.env.SEMIO_QUEUE_INTEROP_BINARY || join(generated, "entry", "debug", "examples", "lease-reader-interop");
const leaseModule = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts");
const { acquireQueuedResourceLease, resourceLeasePathV1, resourceQueueClaimV1, resourceQueueCatalogPathV1 } = await import(pathToFileURL(leaseModule).href);
const scratch = await mkdtemp(join(generated, "qr"));
const directory = join(scratch, "l");
const image = join(scratch, "i");
await mkdir(directory); await mkdir(image);
const resource = "native-fixed-image:" + image;
const database = resourceLeasePathV1(directory, resource);
const queue = database.replace(/\.sqlite$/, ".queue");
const signal = new AbortController().signal;
const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
const jsLease = (mode: "shared" | "exclusive", owner: string, extra: object = {}) =>
  acquireQueuedResourceLease({directory, resource, mode, owner, signal, timeoutMs:5000, sharedCohort:mode==="shared", ...extra});
async function launch() {
  const child = spawn(binary, [database, resource, "--register"], {stdio:["pipe","pipe","pipe"]});
  let stdout = "", stderr = "";
  child.stdout.on("data", chunk => stdout += chunk);
  child.stderr.on("data", chunk => stderr += chunk);
  const exited = once(child, "exit").then(([code, signal]) => ({code, signal, stdout, stderr}));
  return {child, exited, output:() => stdout, error:() => stderr};
}
async function line(process: Awaited<ReturnType<typeof launch>>) {
  for (let i=0;i<200;i++) {
    const matched = /^queued ([^\n]+)\n/.exec(process.output());
    if (matched) return matched[1];
    if (process.child.exitCode !== null || process.child.signalCode !== null) throw Error("Rust registration refused: " + process.error());
    await sleep(25);
  }
  process.child.kill(); throw Error("Rust registration did not finish");
}
async function close(process: Awaited<ReturnType<typeof launch>>) {
  process.child.stdin.end("\n");
  const result = await Promise.race([process.exited,sleep(5000).then(()=>{process.child.kill();throw Error("Rust cleanup timed out")})]);
  assert.equal(result.code,0,result.stderr);
}
async function absent(path: string) { try { await stat(path); return false; } catch (error) { if ((error as NodeJS.ErrnoException).code==="ENOENT") return true; throw error; } }
function lock(path: string) { const db=new Database(path,{readwrite:true,create:false}); db.exec("PRAGMA busy_timeout=0; BEGIN EXCLUSIVE"); return db; }
let rust: Awaited<ReturnType<typeof launch>> | undefined;
let writer: Awaited<ReturnType<typeof jsLease>> | undefined;
try {
  const warm=await jsLease("shared","provision"); warm.release();
  rust=await launch();
  const ticketName=await line(rust);
  const ticketPath=join(queue,ticketName);
  const payload=JSON.parse(await readFile(ticketPath,"utf8"));
  assert.deepEqual(payload,{version:1,pid:rust.child.pid,mode:"shared",sharedCohort:true});
  const claim=resourceQueueClaimV1(directory,resource,ticketName);
  const claimPath=resourceLeasePathV1(claim.directory,claim.resource);
  const read=new Database(claimPath,{readonly:true,create:false});
  assert.deepEqual(read.query("SELECT version,resource FROM semio_resource_lease WHERE id=1").get(),{version:1,resource:claim.resource});
  read.close();
  assert.throws(()=>{const db=lock(claimPath);db.close()}, /busy|locked/i, "Rust must hold the real claim transaction");
  let waited=false,entered=false;
  const pending=jsLease("exclusive","peer-writer",{onWait:()=>{waited=true}}).then(value=>{entered=true;return value});
  for(let i=0;i<200&&!waited;i++) await sleep(25);
  assert(waited && !entered,"JS writer must wait behind the Rust ticket without a data lock");
  assert((await readdir(queue)).includes(ticketName));
  await close(rust); rust=undefined;
  writer=await Promise.race([pending,sleep(5000).then(()=>{throw Error("writer did not proceed after Rust queue cleanup")})]);
  assert(await absent(ticketPath),"Rust ticket still exists after close");
  assert(await absent(claimPath),"Rust claim still exists after close");
  writer.release(); writer=undefined;
  const paths=[resourceQueueCatalogPathV1(directory),resourceLeasePathV1(join(directory,"claims"),"resource-directory-admission:v1")];
  for(const path of paths){
    const held=lock(path);
    try {
      const before=(await readdir(queue)).sort();
      const refused=await launch();
      const result=await Promise.race([refused.exited,sleep(5000).then(()=>{refused.child.kill();throw Error("blocked admission did not refuse")})]);
      assert.notEqual(result.code,0,"Rust accepted locked catalog or claims admission");
      assert(!result.stdout.startsWith("queued "));
      assert.deepEqual((await readdir(queue)).sort(),before,"Rust published while admission was held");
    } finally { held.exec("ROLLBACK"); held.close(); }
  }
  console.log(JSON.stringify({version:1,payload:true,claimHeld:true,peerWriterWaited:true,cleanup:true,catalogRefusal:true,claimAdmissionRefusal:true,dataLockByRust:false}));
} finally {
  if(rust){rust.child.kill(); await rust.exited.catch(()=>{});}
  writer?.release();
  await rm(scratch,{recursive:true,force:true});
}
