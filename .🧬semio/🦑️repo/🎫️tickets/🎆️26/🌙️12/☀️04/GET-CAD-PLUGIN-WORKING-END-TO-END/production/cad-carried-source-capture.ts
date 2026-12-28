/** 📦️ Captures a locked, repository-owned CAD source generation for the carried build worker. */
import { existsSync } from "node:fs";
import { opendir } from "node:fs/promises";
import { join, resolve } from "node:path";

const workspace = process.cwd();
const [output, workerPrefixText, option] = process.argv.slice(2);
if (option !== undefined && option !== "--check") throw Error("Unknown capture option");
const workerPrefix = Number(workerPrefixText);
if (!output || !Number.isSafeInteger(workerPrefix) || workerPrefix < 1 || workerPrefix > 100) {
  throw Error("Provide an output receipt path and the verified worker source path prefix length");
}

const receiptPath = resolve(output);
const snapshotApi = join(workspace, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot");
const { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1, checkoutStageNameV1 } = await import(join(snapshotApi, "🟦️.ts"));
const { checkoutSnapshotShortBaseV1 } = await import(join(snapshotApi, "🏠️short-base/🟦️.ts"));
const { generatedOutputDirectoryV1 } = await import(join(snapshotApi, "🚫️generated-output/🟦️.ts"));
const policy = checkoutSnapshotProtocolV1();
const sourceEntries: string[] = policy.closureRootEntries.filter((path: string) => existsSync(join(workspace, path)));
const stage = checkoutStageNameV1(process.pid, "00000000", undefined, process.platform);
const localPrefix = join(checkoutSnapshotShortBaseV1(workspace), stage).length + 1;
const available = 256 - Math.max(localPrefix, workerPrefix);
const omitted = new Set<string>();
const excluded = new Set<string>([...policy.excludeEverywhere, ...policy.linkEverywhere]);

const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);

async function readPaths(path: string): Promise<void> {
  const full = join(workspace, path);
  for await (const entry of await opendir(full)) {
    stop.signal.throwIfAborted();
    if (excluded.has(entry.name)) continue;
    const relative = path ? path + "/" + entry.name : entry.name;
    if (generatedOutputDirectoryV1(relative, policy.generatedOutputDirectories)) continue;
    if (entry.isDirectory()) {
      await readPaths(relative);
      continue;
    }
    if (!entry.isFile()) throw Error("Unsupported carried source entry " + relative);
    if (/^\.env$|\.(?:p12|pfx|pem|key)$/iu.test(entry.name)) throw Error("Review credential-named source before sending " + relative);
    if (relative.length <= available) continue;
    if (!relative.split("/").some(part => part.startsWith("🧪️"))) {
      throw Error("Required carried source exceeds the path limit " + relative);
    }
    omitted.add(relative);
  }
}

async function closureOf(path: string): Promise<string[]> {
  if (omitted.has(path)) return [];
  if (![...omitted].some(row => row.startsWith(path + "/"))) return [path];
  const result: string[] = [];
  for await (const entry of await opendir(join(workspace, path))) {
    result.push(...await closureOf(path + "/" + entry.name));
  }
  return result;
}

const hubLock = "🌎️hub/Cargo.lock";
const digest = async (path: string) => new Bun.CryptoHasher("sha256").update(await Bun.file(path).bytes()).digest("hex");
try {
  const fs = await import("node:fs/promises");
  for (const root of sourceEntries) {
    if ((await fs.lstat(join(workspace, root))).isDirectory()) await readPaths(root);
  }
  const closure = (await Promise.all(sourceEntries.map(closureOf))).flat();
  const lockSha256 = await digest(join(workspace, hubLock));
  if (option === "--check") {
    console.log(JSON.stringify({ available, sourceEntries: sourceEntries.length, closure: closure.length, lockSha256, omitted: [...omitted].sort() }));
    process.exitCode = 0;
  } else {
    await captureCurrent(closure, lockSha256);
  }
} finally {
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", interrupt);
}

async function captureCurrent(closure: string[], lockSha256: string): Promise<void> {
  const snapshot = await captureCheckoutSnapshotV1({
    workspace, entries: sourceEntries, closure, omitGeneratedOutputs: true, settle: false,
    signal: stop.signal, onEvent: console.error, onProgress: (event: { text: string }) => console.error(event.text),
  });
  const result = await digest(join(snapshot.root, hubLock));
  if (result !== lockSha256 || result !== await digest(join(workspace, hubLock))) throw Error("CAD lock changed during source capture");
  const receipt = { ...snapshot, lockSha256, available, omitted: [...omitted].sort() };
  await Bun.write(receiptPath, JSON.stringify(receipt, null, 2) + "\n");
  console.log(JSON.stringify({ root: snapshot.root, digest: snapshot.digest, bytes: snapshot.bytes, files: snapshot.files, omitted: omitted.size }));
}
