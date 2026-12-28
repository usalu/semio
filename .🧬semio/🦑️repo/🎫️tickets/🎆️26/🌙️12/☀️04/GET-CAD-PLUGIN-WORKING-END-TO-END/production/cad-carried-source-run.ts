/** 🚚️ Validates and retains the captured CAD source while submitting its locked compiler request. */
import { createReadStream } from "node:fs";
import { mkdir, stat } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";

const workspace = process.cwd();
const [input, output, target] = process.argv.slice(2);
const worker = target ?? "";
if (!input || !output || !/^g1-m\d{2}$/u.test(worker)) {
  throw Error("Provide the capture receipt, the artifact directory and the qualified worker");
}

const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const framework = "🧰️framework/🔨️modules/🏃️process/🏗️build";
const { checkoutSnapshotProtocolV1, withExistingCheckoutSnapshotV1 } = await import(join(workspace, framework, "📸️checkout-snapshot/🟦️.ts"));
const { carriedPathIsV1, CARRIED_SOURCE_POLICY_V1: policy } = await import(join(workspace, repo, "🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🟦️.ts"));
const { rowsName, receiptName } = checkoutSnapshotProtocolV1();

const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);

const currentLock = "🌎️hub/Cargo.lock";
const sha = async (path: string) => new Bun.CryptoHasher("sha256").update(await Bun.file(path).bytes()).digest("hex");
const capture = await Bun.file(input).json();
if (typeof capture.root !== "string" || !/^[a-f0-9]{64}$/u.test(capture.digest) ||
    !/^[a-f0-9]{64}$/u.test(capture.lockSha256) || !Number.isSafeInteger(capture.available) ||
    capture.available < 1 || capture.available > 256) throw Error("Invalid CAD source capture receipt");
const preflight = resolve(dirname(input), "../production/cad-path-closure-preflight.py");

try {
  const code = await withExistingCheckoutSnapshotV1(workspace, capture.root, stop.signal, async (held: { root: string; digest: string; bytes: number }) => {
    if (held.digest !== capture.digest || held.bytes > policy.limits.content) throw Error("Captured source differs from the preflight receipt");
    if (await sha(join(held.root, currentLock)) !== capture.lockSha256 || await sha(join(workspace, currentLock)) !== capture.lockSha256) {
      throw Error("CAD release lock is newer than the carried source");
    }
    const ledger = createInterface({ input: createReadStream(join(held.root, rowsName)), crlfDelay: Infinity });
    let count = 0;
    for await (const line of ledger) {
      stop.signal.throwIfAborted();
      const [kind, path] = line.split("\t");
      if (path.split("/").some(part => policy.exclude.names.includes(part))) continue;
      if (kind !== "f" || !carriedPathIsV1(path) || path.length > capture.available) {
        throw Error("Source path cannot be carried to the selected worker " + path);
      }
      count += 1;
    }
    const metadata = await Promise.all([stat(join(held.root, rowsName)), stat(join(held.root, receiptName))]);
    if (count + metadata.length > policy.limits.files || held.bytes + metadata.reduce((sum, file) => sum + file.size, 0) > policy.limits.content) {
      throw Error("Source exceeds the carried build limit");
    }
    const check = Bun.spawn(["repo", "tools", "exec", "--light", "--cwd=" + held.root, "python3", "--", preflight, "🌎️hub/Cargo.toml"], {
      cwd: workspace, stdin: "ignore", stdout: "inherit", stderr: "inherit",
    });
    if (await check.exited !== 0) throw Error("The captured CAD Cargo workspace has missing paths");
    stop.signal.throwIfAborted();
    console.log(JSON.stringify({ sourceDigest: held.digest, lockSha256: capture.lockSha256, files: count, worker }));
    await mkdir(output, { recursive: true });
    const run = Bun.spawn([
      "repo", "fleet", "run", "--on", worker, "--memory=1152", "--headroom=2176", "--seconds=14400",
      "cargo", "carried", "--source=" + held.root, "--action=build", "--configuration=release",
      "--parallelism=1", "--target=wasm32-wasip2", "--packages=semio-hub-cad-component", "--output=" + resolve(output), "🌎️hub",
    ], { cwd: workspace, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
    const cancel = () => run.kill("SIGINT");
    stop.signal.addEventListener("abort", cancel, { once: true });
    try {
      if (stop.signal.aborted) cancel();
      return await run.exited;
    } finally {
      stop.signal.removeEventListener("abort", cancel);
    }
  });
  process.exitCode = code;
} finally {
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", interrupt);
}
