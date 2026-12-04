/** 🦊 Rehold the published V9 source for a retained acceptance stage. */
import { createHash } from "node:crypto";
import { closeSync, existsSync, lstatSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { spawn } from "node:child_process";
import { pathToFileURL } from "node:url";
import components from "./process-acceptance-components.json";

const ticket = import.meta.dir, root = resolve(ticket, "../../../../../../.."), generated = join(ticket, "🗑️generated");
const sourceTag = "full-d1204-wasi-mesh-v9", defaultTag = "full-d1204-firefox-v9-reactivation";
const digest = "sha256:d0bfa4313d4622d42e923e24167cdc79b2b633abcceb982faf16bed2ba31866f";
const identities = {
 process: "fa61e33c8f6ebd88d09929170cd28b65dd11c94acc8c903f176ab8b64c98fb5b f8d5e091ab9d720a594503ad092810abc1cfc496bc834468a671864eeb42c219",
 robotic: "f59e59064eb378def5098e99ad971c9535c85bd369e012d9eabfcf665cef5869 625172e96aae1f6b184f84ac93263f51a739fd502149a8f11a8789b371406ce0",
};
const hash = (bytes: Buffer) => createHash("sha256").update(bytes).digest("hex");
export function evidence(receiptBytes: Buffer, manifestBytes: Buffer, base: string, lane: string, digestOf: (rows: Map<string,string>) => string, laneReceipt?: Buffer) {
 const receipt = JSON.parse(receiptBytes.toString()), manifest = JSON.parse(manifestBytes.toString());
 if (receipt.version !== 1 || receipt.mode !== "root" || receipt.consistent !== true || receipt.liveRoot !== root || receipt.snapshotRoot !== join(base,lane) || receipt.digest !== digest || !Number.isSafeInteger(receipt.files)) throw Error("Original source receipt mismatch");
 if (laneReceipt) {
  const authoritative = JSON.parse(laneReceipt.toString());
  for (const key of ["version","mode","consistent","liveRoot","snapshotRoot","digest","files"]) if (authoritative[key] !== receipt[key]) throw Error("Lane receipt mismatch");
 }
 if (manifest.version !== 1 || manifest.open !== false || !manifest.entries || typeof manifest.entries !== "object" || Array.isArray(manifest.entries)) throw Error("Invalid lane manifest");
 const rows = new Map<string,string>();
 for (const [path, entry] of Object.entries(manifest.entries)) {
  if (!Array.isArray(entry) || typeof entry[0] !== "string" || typeof entry[1] !== "string") throw Error("Invalid manifest entry");
  rows.set(path, entry[1]);
 }
 if (rows.size !== receipt.files || digestOf(rows) !== digest) throw Error("Lane manifest digest mismatch");
 return hash(manifestBytes);
}
export async function exactLane<T>(take: () => Promise<{lane:string;busy:boolean;release:()=>void}>, lane: string, work: () => Promise<T>): Promise<T> {
 const lease = await take();
 try { if (lease.busy || lease.lane !== lane) throw Error("Original source lane is concurrently held"); return await work(); }
 finally { lease.release(); }
}
export async function runStage(command: string[], env: NodeJS.ProcessEnv, log: number) {
 const child = spawn(command[0]!, command.slice(1), {cwd:root, env, stdio:["ignore",log,log], detached:process.platform!=="win32", windowsHide:true});
 let cancelled = false, timer: ReturnType<typeof setTimeout> | undefined;
 const cancel = () => {
  if (cancelled) return; cancelled = true;
  if (process.platform === "win32") child.kill("SIGTERM");
  else { try { process.kill(-child.pid!, "SIGTERM"); } catch {} }
  timer = setTimeout(() => { if (process.platform === "win32") spawn("taskkill", ["/PID",String(child.pid),"/T","/F"], {stdio:"ignore"}); else { try { process.kill(-child.pid!, "SIGKILL"); } catch {} } }, 8000);
 };
 process.on("SIGINT",cancel); process.on("SIGTERM",cancel);
 try {
  const code = await new Promise<number>((done,reject) => { child.once("error",reject); child.once("close",(code,signal)=>done(code ?? (signal === "SIGINT" ? 130 : 143))); });
  if (cancelled) {
   if (process.platform !== "win32") {
    const deadline=Date.now()+8000;
    while (Date.now()<deadline) { try { process.kill(-child.pid!,0); } catch { break; } await new Promise(resolve=>setTimeout(resolve,50)); }
    try { process.kill(-child.pid!,"SIGKILL"); } catch {}
   }
   throw Error("Retained stage cancelled");
  }
  if (code !== 0) throw Error(`Retained stage exited ${code}`);
 } finally { if (timer) clearTimeout(timer); process.off("SIGINT",cancel); process.off("SIGTERM",cancel); }
}
async function main() {
 const [option, supplied, following, extra] = process.argv.slice(2);
 const check = option === "--check", materials = option === "--materials", queued = option === "--after-materials";
 const named = option === "--tag" || materials, tag = queued ? following : named ? supplied : defaultTag;
 const portableTag = /^[a-z0-9][a-z0-9-]{0,38}$/u;
 if (extra !== undefined || (!queued && following !== undefined) || (option !== undefined && !queued && !named && !check)
  || (!queued && !named && supplied !== undefined) || !tag || !portableTag.test(tag)
  || (queued && (!supplied || supplied === tag || !portableTag.test(supplied))))
  throw Error("Expected no arguments, --check, --tag RUN, --materials RUN, or --after-materials MATERIALS RUN");
 const engine = await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts")).href);
 const base = await engine.snapshotBaseV1(root), lane = "process-acceptance-d1201";
 const source = join(generated,`acceptance-source-${sourceTag}.json`), manifest = join(base,`${lane}.manifest.json`), laneReceipt = join(base,`${lane}.receipt.json`);
 let phase = "source", result = 1;
 if (!check) writeFileSync(join(generated,`${tag}-controller.claim`),`${process.pid}\n`,{flag:"wx"});
 try {
  if (queued) {
   phase = "material-prerequisite";
   const status = join(generated, `${supplied}-controller.status`);
   const owner = Number(readFileSync(join(generated, `${supplied}-controller.claim`), "utf8").trim());
   if (!Number.isSafeInteger(owner) || owner <= 0) throw Error("Invalid material controller PID");
   const terminal = () => existsSync(status) ? readFileSync(status, "utf8").trim() : "";
   let outcome = terminal();
   while (!/^[a-z-]+ status=[01]$/u.test(outcome)) {
    try { process.kill(owner, 0); } catch {
     outcome = terminal();
     if (!/^[a-z-]+ status=[01]$/u.test(outcome)) throw Error("Material controller exited without a receipt");
     break;
    }
    await Bun.sleep(2000);
    outcome = terminal();
   }
   if (outcome !== "complete status=0") throw Error(`Material build and publication did not complete: ${outcome}`);
   phase = "source";
  }
  await exactLane(() => engine.snapshotTakeLaneV1(base,lane), lane, async () => {
   if (!lstatSync(join(base,lane)).isDirectory()) throw Error("Original lane absent");
   const receiptBytes = readFileSync(source), laneBytes = existsSync(laneReceipt) ? readFileSync(laneReceipt) : undefined;
   const first = evidence(receiptBytes,readFileSync(manifest),base,lane,engine.snapshotDigestV1,laneBytes);
   if (readFileSync(join(generated,`${sourceTag}.status`),"utf8").trim() !== "published status=0") throw Error("Original publication did not succeed");
   for (const name of ["process","robotic"] as const) if (readFileSync(join(generated,`${sourceTag}-${name}-identity.value`),"utf8").trim() !== identities[name]) throw Error("Original publication identity mismatch");
   if (check) { console.log(`Held original lane ${lane} ${digest}`); return; }
   Bun.gc(true);
   phase = materials ? "material-build-publication" : "grouped-firefox";
   const env = {...process.env, SEMIO_LANGUAGE:"en", PROCESS_ACCEPTANCE_SOURCE_TAG:sourceTag, EXPECTED_PROCESS_IDENTITY:identities.process, EXPECTED_ROBOTIC_IDENTITY:identities.robotic, V:`${tag}-b`, BROWSER_RETRY_PREVIEW:"1"};
   const command = materials
    ? ["/bin/zsh", join(ticket, "build-material-extensions.sh"), tag]
    : ["/bin/zsh", join(ticket, "run-grouped-browser-acceptance.sh"), "--history-reference", "--history-capability"];
   try {
    if (!materials) {
     phase = "dependency-proof";
     const proofLog = openSync(join(generated, `${tag}-controller-dependencies.log`), "wx");
     const snapshot = join(base, lane);
     const target = join(generated, "native", "target", "wasm32-wasip2", "wasm-prototype");
     try {
      for (const component of components) {
       const stem = component.packageName.replaceAll("-", "_"), artifact = join(target, `${stem}.wasm`);
       await runStage(["repo", "tools", "exec", "--light", "python", "--", "-B", join(ticket, "dependency-proof.py"),
        "--artifact", artifact, "--depfile", join(target, `${stem}.d`), "--manifest", manifest,
        "--receipt", source, "--marker", `${artifact}.build-start`, "--snapshot", snapshot, "--live", root,
        "--cwd", join(snapshot, component.workspace), "--output", join(generated, `${tag}-${component.pluginId}-dependencies.json`),
       ], env, proofLog);
      }
     } finally { closeSync(proofLog); }
     phase = "activation";
     const activationLog = openSync(join(generated,`${tag}-controller-activation.log`), "wx");
     try { await runStage([process.execPath, join(ticket, "activate-published-process.ts")], env, activationLog); }
     finally { closeSync(activationLog); }
     phase = "grouped-firefox";
    }
    const log = openSync(join(generated,`${tag}-controller-${materials ? "materials" : "browser"}.log`), "wx");
    try { await runStage(command, env, log); } finally { closeSync(log); }
   } finally {
    if (!readFileSync(source).equals(receiptBytes) || (laneBytes ? !existsSync(laneReceipt) || !readFileSync(laneReceipt).equals(laneBytes) : existsSync(laneReceipt)) || evidence(receiptBytes,readFileSync(manifest),base,lane,engine.snapshotDigestV1,laneBytes)!==first) {
     phase = "source-verification";
     throw Error("Held source evidence changed");
    }
   }
   phase = "complete";
   result = 0;
  });
 } finally { if (!check) writeFileSync(join(generated,`${tag}-controller.status`),`${phase} status=${result}\n`,{flag:"wx"}); }
}
if (import.meta.main) main().catch(error=>{console.error(error);process.exitCode=1;});
