import assert from "node:assert/strict";
import {readFile,realpath} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";
import {parseCanonicalRecoveryCutV1,requireCanonicalRecoveryCutV1} from "./canonical-recovery-cut";

const [option,...extra]=process.argv.slice(2);assert((option===undefined||option==="--check")&&extra.length===0);
const root=await realpath(process.cwd()),ticket=await realpath(import.meta.dirname),scoped=relative(root,ticket),generated=join(ticket,"🗑️generated"),target=await realpath("/Users/ueli/Documents/jack.semio-tech.com");assert(scoped&&!scoped.startsWith(".."));
const watcher="20261229T183529285Z-47654-k7114m",online="20261229T183306295Z-34826-agjl55",failed="20261229T170027467Z-79614-g16ilb";
const script=(name:string,...args:string[])=>["tools","exec","--light","bun","--",join(scoped,name),...args],stage=join(scoped,"🗑️generated/lz");
const watcherArgs=script("recover-jack-lz-lock.ts",online),canonicalArgs=["stage","lock",stage],onlineArgs=["stage","cargo",stage,"--store=isolated","--configuration=prototype","--","update","--workspace","--manifest-path","✏️s/Cargo.toml"];
const compact=(args:readonly string[])=>new TextDecoder().decode(Buffer.from(["repo",...args].join(" ")).subarray(0,200),{stream:true});
const record=async(id:string)=>JSON.parse(await readFile(join(root,".cache/f/runs",id,"run.json"),"utf8"));
const state=async()=>{const row=await record(watcher);assert.equal(row.id,watcher);assert.equal(row.command,compact(watcherArgs));if(row.state==="running"){assert.equal(row.pid,47654);process.kill(row.pid,0);return "running"}assert.equal(row.state,"finished");assert.equal(row.exitCode,0);return "finished"};
if(option==="--check"){console.log(JSON.stringify({watcher,state:await state()}));process.exit(0)}
const stop=new AbortController(),interrupt=()=>stop.abort(),hold=preparePersistentPhysicalLockV1(join(generated,"jack-before-site-wait.l"));
try{
 assert(hold.tryLock("exclusive"),"Recovery waiter already active");process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
 while(await state()==="running"){hold.verify();console.log("Waiting for the exact canonical lock recovery.");await delay(20000,undefined,{signal:stop.signal})}
 const parent=await readCompletedRepoRunV1(root,watcher,watcherArgs),warm=await readCompletedRepoRunV1(root,online,onlineArgs),id=parseCanonicalRecoveryCutV1(parent.log,failed,online),child=await readCompletedRepoRunV1(root,id,canonicalArgs);
 assert.equal(requireCanonicalRecoveryCutV1(parent.log,parent.record,warm.record,child.record,failed,online),id);
 assert.deepEqual(await readCompletedRepoRunV1(root,watcher,watcherArgs),parent);assert.deepEqual(await readCompletedRepoRunV1(root,online,onlineArgs),warm);assert.deepEqual(await readCompletedRepoRunV1(root,id,canonicalArgs),child);
 hold.verify();const successor=await runRecordedRepoV1(root,script("before-site-recovery.ts",id,target),stop.signal);
 console.log(JSON.stringify({watcher,online,canonical:id,successor:successor.record.id}));
}finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);hold.close()}
