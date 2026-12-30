import assert from "node:assert/strict";
import { test } from "node:test";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { run } from "./bim-acceptance-runner.mjs";

const generated = new URL("./🗑️generated/", import.meta.url);
const pause = ms => new Promise(resolve => setTimeout(resolve, ms));
async function scratch(body) {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(new URL("cancel-child-", generated));
  try { await body(folder); } finally { await rm(folder, { recursive: true, force: true }); }
}

 test("pre-aborted acceptance refuses before creating log or spawning child", async () => scratch(async folder => {
  const log = join(folder, "pre.log"), marker = join(folder, "spawned");
  const stop = new AbortController(); stop.abort(new Error("pre-aborted"));
  let failure;
  try { await run(process.execPath, ["-e", "require(\"node:fs\").writeFileSync(process.env.TEST_MARKER, \"started\")"], { ...process.env, TEST_MARKER: marker }, log, stop.signal); }
  catch (error) { failure = error; }
  assert.ok(failure, "pre-aborted call must reject");
  assert.equal(existsSync(log), false, "pre-aborted call created a log");
  assert.equal(existsSync(marker), false, "pre-aborted call spawned its child");
}));

test("aborting an active direct child settles and retains its emitted log", async () => scratch(async folder => {
  const log = join(folder, "active.log"), stop = new AbortController();
  const work = run(process.execPath, ["-e", "console.log(\"child-ready\");setTimeout(()=>{},1600)"], { ...process.env }, log, stop.signal);
  let ready = false;
  for (let attempt = 0; attempt < 120; attempt++) {
    try { if ((await readFile(log, "utf8")).includes("child-ready")) { ready = true; break; } } catch (error) { if (error.code !== "ENOENT") throw error; }
    await pause(10);
  }
  if (!ready) { stop.abort(); await work.catch(() => {}); assert.fail("child did not emit ready output"); }
  stop.abort(new Error("active-abort"));
  let failure;
  try { await work; } catch (error) { failure = error; }
  assert.ok(failure, "aborted active child must reject");
  assert.match(await readFile(log, "utf8"), /child-ready/u);
}));
