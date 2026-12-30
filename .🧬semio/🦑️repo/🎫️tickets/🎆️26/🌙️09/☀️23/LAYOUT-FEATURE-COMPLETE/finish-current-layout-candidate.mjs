/** 📦️ Stages a private Layout candidate after the exact native and React releases finish. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { link, readFile, rm, writeFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const [nativeRun, hostRun, sourceCut, tag, hostCut = sourceCut, ...extra] = process.argv.slice(2);
const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
assert.ok(runId.test(nativeRun) && runId.test(hostRun) && /^[a-f0-9]{64}$/u.test(sourceCut) && /^[a-f0-9]{64}$/u.test(hostCut) &&
  /^c-[a-z0-9-]{1,14}$/u.test(tag) && !extra.length);
const workspace = process.cwd();
const ticket = fileURLToPath(new URL(".", import.meta.url));
const script = "./" + relative(workspace, join(ticket, "stage-layout-catalog.ts"));
const managedGuest = ".cache/b/p/m/browser/release/modules/📏️layout";
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const control = new AbortController();
const stop = () => control.abort();
const env = { ...process.env };
for (const key of ["SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TOOL_RUN"]) delete env[key];
const read = path => readFile(path, { signal: control.signal });
const monitored = async (id, command) => {
  const directory = join(workspace, ".cache/f/runs", id);
  while (true) {
    const run = JSON.parse(await read(join(directory, "run.json")));
    assert.ok(run.id === id && run.command.includes(command), "Expected this release stage");
    if (run.state !== "running") {
      assert.ok(run.state === "finished" && run.exitCode === 0, "Release stage failed " + id);
      return (await read(join(directory, "output.log"))).toString();
    }
    await delay(15_000, undefined, { signal: control.signal });
  }
};
const execute = async (...args) => new Promise((ok, fail) => {
  const child = spawn("repo", ["tools", "exec", "--light", "--language=en", "bun", "--", script, ...args], {
    env, stdio: "inherit", signal: control.signal,
  });
  child.once("error", fail);
  child.once("close", code => code === 0 ? ok() : fail(Error(args[0] + " failed with exit code " + code)));
});
process.once("SIGTERM", stop);
process.once("SIGINT", stop);
try {
  const output = await monitored(nativeRun, "stage-layout-catalog.ts publish-layout-release-component");
  const roots = new Set(output.split("\n").flatMap(line => {
    const match = /^\[snapshot\] source root (.+) digest ([a-f0-9]{64})$/u.exec(line);
    return match?.[2] === sourceCut ? [match[1]] : [];
  }));
  assert.equal(roots.size, 1, "The native release must match its retained source");
  const [cutRoot] = roots;
  const bytes = await read(join(managedGuest, "🧾️receipt.json"));
  const receipt = JSON.parse(bytes);
  assert.deepEqual([receipt.pluginId, receipt.profile], ["layout", "release"]);
  const sources = JSON.parse(await read(join(managedGuest, "🧾️sources.json")));
  const command = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📕️export-pdf/🦀️.rs";
  assert.equal(sources.sourceTreeDigest, receipt.sourceTreeDigest);
  assert.equal(new Map(sources.rows).get(command), sha(await read(join(cutRoot, command))), "The guest must include the approved PDF command");
  await execute("stage-layout-release-session");
  assert.equal(sha(await read(join(managedGuest, "🧾️receipt.json"))), sha(bytes));
  const marker = join(ticket, "🗑️generated", "layout-session-" + sourceCut.slice(0, 12) + ".json");
  const markerValue = { nativeRun, sourceCut, guestCut: sourceCut, guestReceipt: sha(bytes) };
  const part = marker + "-" + process.pid + ".tmp";
  await writeFile(part, JSON.stringify(markerValue) + "\n", { flag: "wx", signal: control.signal });
  try {
    await link(part, marker).catch(error => { if (error.code !== "EEXIST") throw error; });
    assert.deepEqual(JSON.parse(await read(marker)), markerValue);
  } finally {
    await rm(part, { force: true });
  }
  await monitored(hostRun, "stage-layout-catalog.ts build-layout-react-release");
  await execute("pack-layout-inventory", hostRun, hostCut, nativeRun, sourceCut, tag);
} finally {
  process.off("SIGTERM", stop);
  process.off("SIGINT", stop);
}
