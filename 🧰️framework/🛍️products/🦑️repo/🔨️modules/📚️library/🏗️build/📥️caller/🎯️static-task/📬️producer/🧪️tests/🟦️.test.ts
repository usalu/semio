import { createHash } from "node:crypto";
import { mkdtemp, mkdir, realpath, readdir, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import policy from "../../../../📸️snapshot/🔣️.json" with { type: "json" };
import { readStaticProducerRecordV1, withStaticProducerRecordsV1, writeStaticProducerRecordV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("physical producer slots authenticate their reserved path, owner, settlement, and retirement", async () => {
  const root = await realpath(await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "static-producer-")));
  const lane = join(root, policy.storage.directory, "cut"), lock = lane + policy.storage.lockSuffix;
  const { outputs, cases, ...binding } = fixture;
  const requests = outputs.map(owner => ({ path: join(root, "products", owner), owner }));
  const sha256 = createHash("sha256").update("fixture").digest("hex");
  const db = new Database(":memory:");
  try {
    await mkdir(lane, { recursive: true });
    await mkdir(lock);
    await withStaticProducerRecordsV1(lane, binding, requests, async slots => {
      expect(await readdir(lock)).toHaveLength(requests.length);
      const artifact = { ...requests[0]!, files: [{ path: ".semio-artifact.json", bytes: 7, sha256 }] };
      for (const row of cases) {
        const terminal = db.query("SELECT ? IN ('correct', 'duplicate') AS value").get(row.attempt) as { value: number };
        expect(Boolean(terminal.value), row.name).toBe(row.terminal);
        const slot = slots[0]!;
        if (row.attempt === "read") expect(() => readStaticProducerRecordV1(lane, binding, slot)).toThrow("did not publish");
        if (row.attempt === "foreign") expect(() => writeStaticProducerRecordV1(lane, binding, slot, { ...artifact, owner: "foreign" })).toThrow("Exact static publication owner");
        if (row.attempt === "correct") writeStaticProducerRecordV1(lane, binding, slot, artifact);
        if (row.attempt === "duplicate") expect(() => writeStaticProducerRecordV1(lane, binding, slot, artifact)).toThrow("twice");
        if (row.terminal) expect(readStaticProducerRecordV1(lane, binding, slot)).toEqual(artifact);
      }
      expect(() => readStaticProducerRecordV1(lane, binding, slots[1]!)).toThrow("did not publish");
      expect(() => readStaticProducerRecordV1(lane, { ...binding, holder: "b".repeat(32) }, slots[0]!)).toThrow("Exact static producer receipt");
    });
    expect(await readdir(lock)).toEqual([]);
  } finally {
    db.close();
    await rm(root, { recursive: true, force: true });
  }
});
