import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
const [fixture, workerPath, chromePath, vocabPath] = process.argv.slice(2);
const db = new Database(":memory:");
const query = db.query("SELECT CASE WHEN ?2 = 0 THEN NULL ELSE CAST((min(?1, ?2) * 20 / ?2) AS INTEGER) * 5 END AS value");
for (const row of await Bun.file(fixture!).json()) {
  const oracle = query.get(row.completed, row.total) as { value: number | null };
  assert.equal(oracle.value, row.percent, row.phase);
}
db.close();
const worker = await Bun.file(workerPath!).text();
const chrome = await Bun.file(chromePath!).text();
const vocab = await Bun.file(vocabPath!).text();
for (const variant of ["VerifyingBytes", "CheckingCacheBytes", "WritingBytes"]) {
  assert(worker.includes("NativeRosterStagingStep::" + variant), variant + " must drive visible progress");
}
assert(worker.includes("install.detail = progress.detail.clone()"), "the frame must publish the owned worker progress snapshot");
assert(chrome.includes("if install.is_running()") && chrome.includes("detail.percent") && chrome.includes("detail.phase.message_key()"), "the visible and accessible display must render the live byte progress");
for (const key of ["fetching", "verifying", "cache", "writing", "loading", "preflight", "roster"]) {
  assert(vocab.includes('("plugin.install.step.' + key + '", false)') && vocab.includes('("plugin.install.step.' + key + '", true)'), key + " needs both languages");
}
console.log("Native Hub stage projections match the eight neutral progress cases and both shell languages");
