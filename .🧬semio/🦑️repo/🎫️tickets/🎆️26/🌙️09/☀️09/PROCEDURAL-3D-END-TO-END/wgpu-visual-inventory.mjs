import { createHash } from "node:crypto";
import { lstatSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { PNG } from "pngjs";
import { wgpuEvidence } from "./🔍️watch-evidence.mjs";
import { wgpuTransferEvidence } from "./🔍️wgpu-transfer-evidence.mjs";

export function pngCensus(bytes) {
  if (bytes.length < 24 || bytes.length > 32 * 1024 * 1024 || bytes.readUInt32BE(16) * bytes.readUInt32BE(20) > 5_000_000) throw Error("PNG extent invalid");
  const { width, height, data } = PNG.sync.read(bytes);
  let visible = false, first = null, varied = false;
  for (let i = 0; i < data.length; i += 4) {
    if (!data[i + 3]) continue;
    visible = true;
    const rgb = `${data[i]},${data[i + 1]},${data[i + 2]}`;
    if (first === null) first = rgb;
    else if (first !== rgb) varied = true;
  }
  return { width, height, blank: !visible || !varied };
}

export function journeyScreenshots(rows, examples) {
  return examples.flatMap(id => ["edit", "view"].map(role => {
    const label = `${role}:${id}`;
    const indices = rows.flatMap((row, i) => row.label === label ? [i] : []);
    if (indices.length !== 1) throw Error(`Missing or duplicate journey row: ${label}`);
    const i = indices[0], row = rows[i];
    const file = `${String(i + 1).padStart(2, "0")}-${label.replace(/[^a-z0-9]+/gi, "-").slice(0, 60)}.png`;
    return { label, file, receipt: row.screenshot };
  }));
}

export function inspectCapture(directory, label, file, receipt, start, end) {
  try {
    if (!receipt || Object.keys(receipt).sort().join(",") !== "bytes,path,sha256" || receipt.path !== file || !Number.isSafeInteger(receipt.bytes) || receipt.bytes <= 0 || !/^[a-f0-9]{64}$/.test(receipt.sha256)) throw Error("Missing exact screenshot receipt");
    const path = join(directory, file), facts = lstatSync(path);
    if (!facts.isFile() || facts.isSymbolicLink() || facts.size !== receipt.bytes || facts.mtimeMs < start - 1000 || facts.mtimeMs > end + 1000) throw Error("Screenshot size or time differs");
    const bytes = readFileSync(path);
    if (createHash("sha256").update(bytes).digest("hex") !== receipt.sha256) throw Error("Screenshot digest differs");
    const census = pngCensus(bytes);
    return { label, path, sha256: receipt.sha256, ...census, status: census.blank ? "blank" : "review" };
  } catch (error) { return { label, status: "invalid", error: String(error) }; }
}

async function main() {
  const [id, pidText, receiptHash, witnessHash] = process.argv.slice(2), pid = Number(pidText);
  if (!/^[A-Za-z0-9_-]{1,64}$/.test(id ?? "") || !Number.isSafeInteger(pid) || pid <= 0 || process.argv.length !== 6 || !/^[a-f0-9]{64}$/.test(receiptHash ?? "") || !/^[a-f0-9]{64}$/.test(witnessHash ?? "")) throw Error("Expected exact canonical run ID, listener PID, activation receipt hash and renderer witness hash");
  const root = join(import.meta.dir, "🗑️generated"), journeyDir = join(root, "wgpu-journey", `canonical-${id}`), transferDir = join(root, "wgpu-transfer", `canonical-${id}`);
  const read = path => JSON.parse(readFileSync(path, "utf8"));
  const journeyPath = join(journeyDir, "results.json"), transferPath = join(transferDir, "results.json");
  const journey = read(journeyPath), identity = read(join(transferDir, "identity.json")), transfer = read(transferPath);
  const start = Date.parse(journey.startedAt), end = Date.parse(journey.finishedAt), now = Date.now();
  if (identity.id !== id || identity.pid !== pid || identity.selected?.process?.pid !== pid || identity.selected?.receiptHash !== receiptHash || identity.selected?.witnessHash !== witnessHash || !Number.isFinite(start) || !Number.isFinite(end) || start < identity.after || start > end || end > identity.started || new URL(journey.url).origin !== identity.origin || new URL(identity.url).origin !== identity.origin || statSync(journeyPath).mtimeMs < end - 1000 || statSync(journeyPath).mtimeMs > identity.started + 1000 || !wgpuTransferEvidence({expected:identity,actual:identity,result:transfer,modified:statSync(transferPath).mtimeMs,now})) throw Error("Canonical run, listener, receipt, URL or time differs");
  const { ORACLES } = await import("./🐍️example-oracle.mjs");
  if (!wgpuEvidence(journey.boot, journey.results, "", journey.failureLines)) throw Error("Canonical journey did not pass");
  const rows = journeyScreenshots(journey.results, Object.keys(ORACLES));
  const captures = rows.map(row => inspectCapture(journeyDir, row.label, row.file, row.receipt, start, end));
  for (const label of ["source", "import", "reload"]) captures.push(inspectCapture(transferDir, `mushroom:${label}`, `${label}-preview.png`, transfer.detail?.screenshots?.[label], identity.started, statSync(transferPath).mtimeMs));
  console.log(JSON.stringify({id,pid,origin:identity.origin,receiptHash:identity.selected.receiptHash,witnessHash:identity.selected.witnessHash, limitation:"Local capture receipts are not signatures; nonblank pixels do not identify geometry. Visual review is required.",captures},null,2));
  if (captures.some(row => row.status !== "review")) process.exitCode = 1;
}
if (import.meta.main) await main();
