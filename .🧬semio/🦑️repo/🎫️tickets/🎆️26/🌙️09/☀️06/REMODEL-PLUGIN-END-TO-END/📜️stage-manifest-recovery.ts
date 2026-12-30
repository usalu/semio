/** 🪼 Stages the manifest-notice repair against a byte-audited static candidate. */
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readdir, readFile, realpath, rename, rm, writeFile } from "node:fs/promises";
import { join, relative, resolve, sep } from "node:path";
import { afterSha256, beforeSha256, manifestNoticeOverlay } from "./📜️manifest-notice-overlay.mjs";

type Asset = Readonly<{ path: string; bytes: number; sha256: string }>;
type Audit = Readonly<{ root: string; files: number; coreSha256: string; findings: readonly unknown[]; inventory: readonly Asset[] }>;

const [baselineArg, auditArg, targetArg] = process.argv.slice(2);
if (!baselineArg || !auditArg || !targetArg || process.argv.length !== 5) throw Error("Supply baseline, baseline audit, and target.");
const generated = await realpath(join(import.meta.dir, "🗑️generated"));
const baseline = await realpath(baselineArg);
const target = resolve(targetArg);
const worker = "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
const expected = process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256;
const audit: Audit = JSON.parse(await readFile(auditArg, "utf8"));
if (baseline === target || ![baseline, target].every(value => value.startsWith(generated + sep)) || resolve(target, "..") !== generated) throw Error("Candidates must use separate generated roots.");
if (!expected || audit.root !== baseline || audit.coreSha256 !== expected || audit.findings.length || audit.files !== audit.inventory.length) throw Error("The baseline needs a successful audit for the verified core.");
const declared = new Map(audit.inventory.map(asset => [asset.path, asset]));
if (declared.size !== audit.files || declared.get(worker)?.sha256 !== beforeSha256) throw Error("The baseline inventory does not identify the sealed worker.");

const scratch = await mkdtemp(join(generated, "manifest-recovery-"));
const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
let seen = 0;
async function copy(directory: string) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const source = join(directory, entry.name);
    const path = relative(baseline, source).split(sep).join("/");
    const output = join(scratch, path);
    if (entry.isDirectory()) {
      await mkdir(output);
      await copy(source);
      continue;
    }
    const asset = declared.get(path);
    if (!entry.isFile() || !asset) throw Error("Unexpected baseline entry: " + path);
    const bytes = await readFile(source);
    if (bytes.length !== asset.bytes || hash(bytes) !== asset.sha256) throw Error("Baseline asset changed: " + path);
    const result = path === worker ? manifestNoticeOverlay(bytes.toString("utf8")) : bytes;
    await writeFile(output, result, { flag: "wx" });
    seen++;
  }
}
try {
  await copy(baseline);
  if (seen !== audit.files || hash(await readFile(join(scratch, worker))) !== afterSha256) throw Error("Incomplete recovery candidate inventory.");
  await rename(scratch, target);
  console.log(JSON.stringify({ baseline, target, files: seen, worker, beforeSha256, afterSha256, coreSha256: expected }));
} finally {
  await rm(scratch, { recursive: true, force: true });
}
