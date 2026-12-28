const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { queue } = require("async");
const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/retirement.json", "utf8"));
(async () => {
  let live = true, release, begun;
  const gate = new Promise(resolve => { release = resolve; });
  const started = new Promise(resolve => { begun = resolve; });
  const q = queue(async pack => { if (!live) return "retired"; if (pack === "old") { begun(); await gate; } return live ? "installed" : "retired"; }, 1);
  const first = q.pushAsync("old"); await started;
  const joined = first.then(value => value === "retired" ? value : "unchanged");
  const pending = q.pushAsync("queued");
  live = false; release();
  assert.deepEqual(await Promise.all([first, joined, pending]), fixture.retiredStatuses);
  const observed = []; const active = queue(async pack => { observed.push(pack); return "installed"; }, 1);
  assert.deepEqual(await Promise.all([active.pushAsync("old"), active.pushAsync("[]")]), fixture.removalStatuses);
  assert.deepEqual(observed, fixture.removalPacks);
})().catch(error => { console.error(error); process.exitCode = 1; });
