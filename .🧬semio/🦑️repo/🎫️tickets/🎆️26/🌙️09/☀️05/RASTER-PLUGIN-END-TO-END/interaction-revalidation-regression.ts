import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { buildRevalidation } from "./interaction-revalidation-bundle.ts";
import fixture from "./interaction-revalidation.fixture.json";

const bundle = await buildRevalidation();
const template = await Bun.file(join(import.meta.dir, "interaction-revalidation-fixture.rs")).text();
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const directory = await mkdtemp(join(generated, "ix-"));
const rustup = Bun.spawn(["repo","tools","exec","--light","rustup","--","which","rustc"], { stdout: "pipe", stderr: "pipe" });
const [toolOutput, toolError, toolCode] = await Promise.all([new Response(rustup.stdout).text(), new Response(rustup.stderr).text(), rustup.exited]);
assert.equal(toolCode, 0, toolError);
const rustc = toolOutput.split("\n").map(line => line.trim()).find(line => /[/\\]rustc(?:\.exe)?$/.test(line));
assert(rustc, "Rust compiler path missing");

function sqliteOracle(row: typeof fixture[number]) {
  const db = new Database(":memory:");
  try {
    db.exec("create table interaction(pruned text, overlay text, hover text, persisted text); insert into interaction values('pruned','old-overlay','old-hover','-');");
    const selection = row.origin === "pick" ? "new-selection" : row.present ? "pruned" : "-";
    const update = db.query("update interaction set pruned = ?, overlay = ?, hover = 'new-hover', persisted = ?");
    const abort = new Error("expected controlled failure");
    const commit = db.transaction(() => {
      update.run(row.origin === "document" && row.present ? "-" : "pruned", row.origin === "document" ? "updated" : "old-overlay", selection);
      if (row.fail !== "none") throw abort;
    });
    let outcome = "ok";
    try { commit(); } catch (error) { assert.equal(error, abort); outcome = "error"; }
    return [outcome, ...db.query("select * from interaction").values()[0]];
  } finally { db.close(); }
}

function compile(source: string, candidate: boolean) {
  const begin = source.indexOf("    async fn revalidate_and_persist_interaction_state(");
  const end = source.indexOf("\n    /// 🕹️ Task 4:", begin);
  assert(begin >= 0 && end > begin, "The exact production revalidation method moved");
  const input = template.replace("__EXACT_REVALIDATION__", source.slice(begin, end))
    .replace("__OPTIONAL_OVERLAY__", candidate ? "None," : "");
  const binary = join(directory, (candidate ? "green" : "red") + (process.platform === "win32" ? ".exe" : ""));
  const result = Bun.spawnSync([rustc, "--edition=2021", "-Awarnings", "-o", binary, "-"], {
    stdin: Buffer.from(input), stdout: "pipe", stderr: "pipe",
  });
  assert.equal(result.exitCode, 0, result.stderr.toString());
  return binary;
}

function read(binary: string, row: typeof fixture[number]) {
  const result = Bun.spawnSync([binary, row.origin, row.fail, String(row.present)], { stdout: "pipe", stderr: "pipe" });
  assert.equal(result.exitCode, 0, result.stderr.toString());
  return result.stdout.toString().trim().split(",");
}

try {
  const red = compile(bundle.original, false);
  const green = compile(bundle.candidate, true);
  let redFailures = 0;
  for (const row of fixture) {
    const expected = sqliteOracle(row);
    assert.deepEqual(expected, row.expected, row.name + " independent SQLite oracle");
    const old = read(red, row);
    if (row.fail === "none") assert.deepEqual(old, expected, row.name + " baseline success");
    else {
      assert.notDeepEqual(old, expected, row.name + " must expose the baseline issue");
      redFailures++;
    }
    assert.deepEqual(read(green, row), expected, row.name + " exact candidate method");
  }
  console.log("Exact revalidation method reproduced " + redFailures + " baseline refusals and passed " + fixture.length + " candidate cases against SQLite.");
} finally {
  await rm(directory, { recursive: true, force: true });
}
