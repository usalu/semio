import { test } from "bun:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { diskPhaseStoreV1 } from "../🟦️.ts";
import { phaseMessageV1, phaseRunSummaryV1 } from "../../🌐️messages/🟦️.ts";

export async function createDiskStoreTests() {
  const base = mkdtempSync(join(tmpdir(), "semio-phase-store-")), root = join(base, "gen");
  try {
    const store = diskPhaseStoreV1(root);
    assert.equal(await store.readReceipt("component:gis"), null);
    await store.writeReceipt("component:gis", '{"receipt":1}', Uint8Array.of(1, 2, 3));
    assert.equal(await store.readReceipt("component:gis"), '{"receipt":1}');
    assert.deepEqual([...(await store.readOutput("component:gis"))!], [1, 2, 3]);
    assert.ok(readdirSync(root).every(name => !name.includes(":") && !name.endsWith(".tmp")));

    writeFileSync(join(root, "orphan.output"), "half");
    assert.equal(await store.readReceipt("orphan"), null);

    const reopened = diskPhaseStoreV1(root);
    assert.equal(await reopened.readReceipt("component:gis"), '{"receipt":1}');

    await store.withLease(async () => { assert.equal(readdirSync(root).includes("lease"), true); await assert.rejects(diskPhaseStoreV1(root).withLease(async () => {}), /held by process .*Prozess/su); });
    assert.equal(existsSync(join(root, "lease")), false);

    const dead = spawnSync(process.execPath, ["-e", ""]).pid!;
    mkdirSync(join(root, "lease")); writeFileSync(join(root, "lease", "owner"), String(dead));
    assert.equal(await store.withLease(async () => "taken over"), "taken over");

    mkdirSync(join(root, "lease")); writeFileSync(join(root, "lease", "owner"), String(process.ppid));
    await assert.rejects(store.withLease(async () => {}), /held by process/u);
    rmSync(join(root, "lease"), { recursive: true });

    store.discard();
    assert.equal(existsSync(root), false);
  } finally { rmSync(base, { recursive: true, force: true }); }

  const run = { reused: ["hub", "component:stdio"], rebuilt: ["component:gis"], rejected: [{ phase: "component:gis", reason: "stale-key" }] };
  assert.equal(phaseRunSummaryV1("en", run), "release phases: reused hub,component:stdio; rebuilt component:gis; rejected component:gis(stale-key)");
  assert.equal(phaseRunSummaryV1("de", { ...run, rejected: [] }), "Release-Phasen: wiederverwendet hub,component:stdio; neu gebaut component:gis; verworfen keine");
  assert.equal(phaseMessageV1("de", "none"), "keine");
  console.log("phase-disk-store-tests: ok");
}

if (import.meta.main) await createDiskStoreTests();

test("disk phase store: atomic receipts, pid lease, bilingual summaries", async () => { await createDiskStoreTests(); });
