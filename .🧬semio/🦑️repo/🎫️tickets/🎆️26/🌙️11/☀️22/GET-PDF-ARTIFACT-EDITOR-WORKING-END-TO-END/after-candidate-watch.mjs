import { spawn } from "node:child_process";
import { lstat, open, readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readStaticRelease } from "./static-release-authority.mjs";
import { reconcile } from "./reconcile-pages-acceptance.mjs";

const candidateName = /^[a-z][a-z0-9-]{0,14}$/u;
const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;

export function watcherState(record, id, firstLine) {
  if (!runId.test(id) || !firstLine.startsWith("Run " + id + ":") ||
      record.version !== 1 || record.id !== id) return "invalid";
  if (record.state === "running" && record.exitCode == null) return "running";
  if (record.state === "finished" && record.exitCode === 0 && Number.isSafeInteger(record.finishedAtMs) && record.finishedAtMs > 0) return "succeeded";
  return "terminal";
}

async function smallText(path, limit) {
  const stat = await lstat(path);
  if (!stat.isFile() || stat.size > limit) throw Error("Invalid managed watcher evidence");
  const buffer = await readFile(path);
  if (buffer.length > limit) throw Error("Invalid managed watcher evidence size");
  return buffer.toString("utf8");
}

export async function watcherHeader(path) {
  const before = await lstat(path, {bigint:true});
  if (!before.isFile()) throw Error("Expected a physical managed watcher log");
  const handle = await open(path, "r");
  try {
    const opened = await handle.stat({bigint:true});
    if (!opened.isFile() || opened.dev !== before.dev || opened.ino !== before.ino) throw Error("Managed watcher log was replaced");
    const buffer = Buffer.alloc(4096);
    const { bytesRead } = await handle.read(buffer, 0, buffer.length, 0);
    const end = buffer.subarray(0,bytesRead).indexOf(10);
    if (end < 0) throw Error("Managed watcher log has no bounded header");
    return buffer.subarray(0,end).toString("utf8").replace(/\r$/u,"");
  } finally {
    await handle.close();
  }
}

export async function resolvePngAcceptance(progress, timingReceipt, recheckSupplemental, signal) {
  signal.throwIfAborted();
  try {
    await progress();
    return "passed";
  } catch (failure) {
    signal.throwIfAborted();
    try {
      await timingReceipt();
      await recheckSupplemental();
    } catch (verification) {
      signal.throwIfAborted();
      throw new AggregateError([failure,verification],"PNG acceptance could not reconcile");
    }
    return "inconclusive";
  }
}

function childExit(script, args, tool, signal) {
  return new Promise((resolve,reject) => {
    const child = spawn("repo", ["tools", "exec", "--light", tool, "--", script, ...args], {stdio:"inherit", signal});
    child.once("error", reject);
    child.once("exit", (code,error) => error || code !== 0 ? reject(Error(script + " failed with " + (error ?? code))) : resolve());
  });
}

async function main(args) {
  const [release, site, prefix, watchId, ...extra] = args;
  const state = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  if (![release,site,prefix].every(value=>candidateName.test(value ?? "")) || !runId.test(watchId ?? "") || !state || extra.length) {
    throw Error("Expected candidate capture, site, browser prefix, and managed watcher ID");
  }
  const directory = fileURLToPath(new URL(".", import.meta.url));
  const generated = join(directory,"🗑️generated");
  const log = join(generated,prefix+"-static-watch.log");
  const record = join(state,"f","runs",watchId,"run.json");
  const paths = {site:join(generated,site),capture:join(generated,release+".json"),proof:join(generated,release+"-coreproof.json"),seal:join(generated,release+"-site-seal.json")};
  const controller = new AbortController();
  const stop = () => controller.abort();
  process.once("SIGINT",stop);
  process.once("SIGTERM",stop);
  let claim;
  try {
    claim = await open(join(generated,release+"-"+prefix+"-after-watch.claim"),"wx");
    await claim.writeFile(JSON.stringify({version:1,watchId,pid:process.pid})+"\n");
    while (true) {
      controller.signal.throwIfAborted();
      const [managed, firstLine] = await Promise.all([smallText(record,8192),watcherHeader(log)]);
      const observed = watcherState(JSON.parse(managed),watchId,firstLine);
      if (observed === "succeeded") break;
      if (observed !== "running") throw Error("Managed browser watcher ended without verified success");
      await sleep(20_000, undefined, {signal:controller.signal});
    }
    const before = await readStaticRelease(paths);
    const base = await reconcile(release,site,prefix);
    if (!base.pass || base.siteSha256 !== before.sha256 || base.componentSha256 !== before.component) throw Error("Base acceptance did not reconcile");
    await childExit(join(directory,"supplemental-candidate.mjs"),[release,site,prefix+"s"],"node",controller.signal);
    const png = await resolvePngAcceptance(
      () => childExit(join(directory,"png-progress-sealed.ts"),[paths.site,paths.seal,prefix+"-png-progress"],"bun",controller.signal),
      () => childExit(join(directory,"verify-png-progress-timing.mjs"),[release,site,prefix],"node",controller.signal),
      () => childExit(join(directory,"supplemental-candidate.mjs"),[release,site,prefix+"s","--verify"],"node",controller.signal),
      controller.signal,
    );
    if (png === "inconclusive") console.log("The PNG archive passed its output oracle before cancellation timing could be observed.");
    const after = await readStaticRelease(paths);
    if (before.sha256 !== after.sha256 || before.captureSha256 !== after.captureSha256 || before.component !== after.component) {
      throw Error("Candidate changed during browser acceptance");
    }
    await childExit(join(directory,"release-handoff-readiness.mjs"),[release,site,prefix],"node",controller.signal);
    console.log("Exact browser acceptance and handoff receipt completed for " + release);
  } finally {
    await claim?.close();
    process.off("SIGINT",stop);
    process.off("SIGTERM",stop);
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  await main(process.argv.slice(2));
}
