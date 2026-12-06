/** 🧰️ Uses the real compiler broker and its ordinary wrapper on a private macOS process tree. */
import assert from "node:assert/strict";
import {existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {join, resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {startAdmissionBrokerV1, unitKeyV1, type UnitObservationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";

const binary = realpathSync(process.argv[2]!);
const workspace = process.cwd();
const ticket = import.meta.dir;
const work = mkdtempSync(join(ticket, "🗑️generated", "wrapper-broker-"));
const rustc = join(homedir(), ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
const clang = new TextDecoder().decode(Bun.spawnSync(["/usr/bin/xcrun", "--find", "clang"]).stdout).trim();
const ld = new TextDecoder().decode(Bun.spawnSync(["/usr/bin/xcrun", "--find", "ld"]).stdout).trim();
const python = resolve(workspace, ".cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14");
const MiB = 2 ** 20;
const deadline = (milliseconds: number) => performance.now() + milliseconds;
const within = async <T>(find: () => T | undefined, until: number) => {
 while (performance.now() < until) {
  const found = find();
  if (found !== undefined) return found;
  await delay(15);
 }
 throw Error("Physical fixture timed out");
};
const exists = (pid: number) => {
 try { process.kill(pid, 0); return true; } catch { return false; }
};
const processTable = () => new TextDecoder().decode(Bun.spawnSync(["/bin/ps","-axo","pid=,ppid=,command="]).stdout)
 .split("\n").flatMap(row => {
  const columns = /^\s*(\d+)\s+(\d+)\s+(.*)$/.exec(row);
  return columns ? [{pid:Number(columns[1]),parent:Number(columns[2]),command:columns[3]!}] : [];
 });
const launch = (endpoint: string, extra: string[]) => {
 const env = {...process.env, SEMIO_BUILD_PASS:"custody-proof", SEMIO_BUILD_BROKER:endpoint,
  CARGO_PRIMARY_PACKAGE:"1", CARGO_PKG_NAME:"fixture", CARGO_PKG_VERSION:"1.0.0"};
 for (const key of ["SEMIO_RUN_DIRECTORY","SEMIO_RUN_ID","SEMIO_SCHEDULED_JOB"] as const) delete env[key];
 return Bun.spawn([binary,rustc,"--crate-name","fixture","--crate-type","bin","--emit","link","--out-dir",".","unit.rs",...extra],
  {cwd:work,env,stdin:"ignore",stdout:"pipe",stderr:"pipe"});
};

process.chdir(work);
writeFileSync("unit.rs", "fn main() { println!(\"fixture\"); }\n");
let child: ReturnType<typeof launch> | undefined;
let broker: Awaited<ReturnType<typeof startAdmissionBrokerV1>> | undefined;
const own = new Set<number>();
async function open() {
 const key = unitKeyV1({crate:"fixture", package:"fixture", version:"1.0.0", target:"host", crateTypes:["bin"]},"dev");
 const history = new Map<string, readonly UnitObservationV1[]>([[key,[{v:1,key,peakRssBytes:76_890_112,outputBytes:0,
  wallMs:2600,cpuMs:130,remainingMs:0,atMs:Date.now(),lines:1}]]]);
 const current = await startAdmissionBrokerV1({physicalBytes:1536*MiB, reserveBytes:0, history,
  parentMemoryAllowanceBytes:768*MiB, available:()=>1536*MiB, warden:()=>"calm", cancels:()=>[],
  endpoint:"broker.sock"});
 current.registerPass({id:"custody-proof",profile:"dev",target:"host"});
 return current;
}
try {
 broker = await open();
 child = launch(broker.endpoint, []);
 const stderr = new Response(child.stderr).text();
 assert.equal(await child.exited, 0, await stderr);
 assert.equal(Bun.spawnSync([join(work, "fixture")]).stdout.toString(), "fixture\n");
 const normal = broker.units();
 assert.equal(normal.length, 1);
 assert.equal(normal[0]?.exit, 0);
 assert.ok(normal[0]!.peakRssBytes > 0);
 assert.equal(broker.stats().running, 0);
 const peak = normal[0]!.peakRssBytes;
 await broker.close();

 writeFileSync("linker", "#!"+python+"\n"+[
  "import json, os, sys",
  "from pathlib import Path",
  "Path('linker.tmp').write_text(str(os.getpid()))",
  "Path('linker.tmp').rename('linker.pid')",
  "os.execv("+JSON.stringify(clang)+",["+JSON.stringify(clang)+", *sys.argv[1:], '-Wl,-filelist,./link-input.fifo'])",
 ].join("\n")+"\n", {mode:0o700});
 assert.equal(Bun.spawnSync(["/usr/bin/mkfifo","link-input.fifo"]).exitCode,0);
 broker = await open();
 child = launch(broker.endpoint, ["-C","linker=./linker"]);
 const failed = new Response(child.stderr).text();
 const linkerDriver = await within(() => existsSync("linker.pid") ? Number(readFileSync("linker.pid","utf8")) : undefined, deadline(20_000));
 own.add(linkerDriver);
 const observed = await within(() => {
  const rows = processTable();
  const driver = rows.find(row=>row.pid===linkerDriver && row.command.startsWith(clang+" "));
  const linker = rows.find(row=>row.parent===linkerDriver && row.command.startsWith(ld+" "));
  if (!driver || !linker) return undefined;
  const compiler=rows.find(row=>row.pid===driver.parent && row.parent===child?.pid && row.command.startsWith(rustc+" "));
  return compiler ? {compiler:compiler.pid, driver:driver.pid, linker:linker.pid} : undefined;
 },deadline(5_000));
 for (const pid of Object.values(observed)) own.add(pid);
 assert.equal(broker.stats().running,1);
 assert.deepEqual(broker.runningSchedulerPids(),[child.pid]);
 const started=performance.now();
 await broker.close();
 assert.equal(await Promise.race([child.exited,delay(8000).then(()=>null)]),1);
 assert.match(await failed,/compiler broker connection lost/);
 await within(()=>[...own].every(pid=>!exists(pid))?true:undefined,deadline(2000));
 assert.equal(broker.stats().running,0);
 assert.equal(broker.units().length,0);
 console.log(JSON.stringify({normal:{exit:0,peakRssBytes:peak,done:1},disconnect:{exit:1,elapsedMs:performance.now()-started,
  compilerPid:observed.compiler,driverPid:observed.driver,linkerPid:observed.linker,live:0,running:0,done:0}}));
} finally {
 if (child?.exitCode===null) child.kill("SIGTERM");
 for (const pid of own) if (exists(pid)) process.kill(pid,"SIGKILL");
 await broker?.close();
 process.chdir(workspace);
 rmSync(work,{recursive:true,force:true});
}
