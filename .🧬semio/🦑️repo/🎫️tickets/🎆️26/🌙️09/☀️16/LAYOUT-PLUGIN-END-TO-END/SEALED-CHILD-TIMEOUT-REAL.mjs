import {strict as assert} from "node:assert";
import {existsSync,readFileSync,rmSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const {runSealedDoorV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts")));
const marker=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/sealed-timeout-terminal-marker");rmSync(marker,{force:true});
const source="const fs=require(\"node:fs\");fs.writeSync(4,\"ready\");process.on(\"SIGTERM\",()=>setTimeout(()=>{fs.writeFileSync(process.argv[1],\"done\");process.exit(0)},350));setInterval(()=>{},1000)";
let detail;const status=await runSealedDoorV1({launch:["--eval",source,marker],snapshotPath:resolve("package.json"),root:process.cwd(),environment:process.env,readsGraph:false,startReportMilliseconds:100,timeoutMilliseconds:300,onNotStarted:value=>{detail=value;}});
assert.equal(status,undefined);assert.equal(detail?.stage,"timeout");assert.ok(existsSync(marker),"timeout returned while the child remained alive");rmSync(marker,{force:true});console.log("Timed out child settled before return");

const ignore="const fs=require(\"node:fs\");fs.writeFileSync(process.argv[1],String(process.pid));fs.writeSync(4,\"ready\");process.on(\"SIGTERM\",()=>{});setInterval(()=>{},1000)";
const force=await runSealedDoorV1({launch:["--eval",ignore,marker],snapshotPath:resolve("package.json"),root:process.cwd(),environment:process.env,readsGraph:false,startReportMilliseconds:100,timeoutMilliseconds:300});
assert.equal(force,undefined);const pid=Number(readFileSync(marker,"utf8"));assert.throws(()=>process.kill(pid,0),error=>error.code==="ESRCH");rmSync(marker,{force:true});console.log("Ignored TERM escalated and the child exited");
