import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { lstat, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

const root = process.cwd(), ticket = import.meta.dir, manifest = join(ticket, "catalog-workflow-encoder", "Cargo.toml"), lock = join(dirname(manifest), "Cargo.lock");
const { runToolV1, createToolAdmissionV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🧰️tools/🟦️.ts"));
const { BUILD_HOST_CAPACITY_POLICY_V1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts"));
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const read = async (path: string) => { const stat = await lstat(path); assert.ok(stat.isFile() && !stat.isSymbolicLink() && await realpath(path) === path, `Regular canonical file required: ${path}`); return readFile(path); };
const actor = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input");
const guarded = [join(root, "Cargo.toml"), join(actor, "🦀️.rs"), join(actor, "📡️wire", "🦀️.rs"), join(actor, "📡️wire", "🌀️wake-poll.rs"), join(actor, "📡️wire", "📄️command-page-poll.rs")];
const sourceBefore = await Promise.all(guarded.map(async path => hash(await read(path))));
const wire = (await read(guarded[2]!)).toString("utf8");
assert.ok(wire.includes("pub mod wake_poll;") && wire.includes("pub mod command_page_poll;"), "Actor wire exports are incomplete");
const manifestBefore = hash(await read(manifest)), prior = await read(lock), output = await mkdtemp(join(ticket, "🗑️generated", "encoder-lock-"));
await writeFile(join(output, "prior.lock"), prior, { flag: "wx", mode: 0o600 });
const controller = new AbortController(), stop = () => controller.abort(new Error("Lock refresh cancelled"));
process.once("SIGINT", stop); process.once("SIGTERM", stop);
const admission = createToolAdmissionV1(BUILD_HOST_CAPACITY_POLICY_V1, { environment: process.env, write: (line: string) => process.stderr.write(line + "\n") });
const run = (args: string[]) => runToolV1("cargo", args, { caller: import.meta.url, root, cwd: root, capture: true, maxBuffer: 128 * 1024 * 1024, admission, signal: controller.signal, onProgress: (progress: {phase:string}) => process.stderr.write(`[encoder-lock] ${progress.phase}\n`) });
try {
  const version = await run(["--version"]);
  assert.equal(hash(await read(lock)), hash(prior), "Lock changed before generation");
  assert.equal(hash(await read(manifest)), manifestBefore, "Manifest changed before generation");
  await run(["generate-lockfile", "--offline", "--manifest-path", manifest]);
  const updated = hash(await read(lock));
  const result = await run(["metadata", "--locked", "--offline", "--format-version", "1", "--manifest-path", manifest]);
  const metadata = JSON.parse(result.stdout);
  assert.ok(Array.isArray(metadata.packages) && metadata.packages.some((row: {manifest_path:string}) => row.manifest_path === manifest), "Expected encoder package missing");
  assert.equal(hash(await read(lock)), updated, "Lock changed during verification");
  assert.equal(hash(await read(manifest)), manifestBefore, "Manifest changed during verification");
  assert.deepEqual(await Promise.all(guarded.map(async path => hash(await read(path)))), sourceBefore, "Actor source changed during refresh");
  await writeFile(join(output, "receipt.json"), JSON.stringify({ version: 1, manifest, manifestSha256: manifestBefore, priorLockSha256: hash(prior), lockSha256: updated, cargoVersion: version.stdout.trim(), packageCount: metadata.packages.length, metadataSha256: hash(Buffer.from(result.stdout)) }) + "\n", { flag: "wx", mode: 0o600 });
  console.log(`[encoder-lock] verified ${join(output, "receipt.json")}`);
} finally { process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop); }
