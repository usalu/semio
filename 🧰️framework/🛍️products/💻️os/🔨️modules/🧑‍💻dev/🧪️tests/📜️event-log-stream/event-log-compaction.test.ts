import { expect, test } from "bun:test";
import { mkdtempSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import law from "../../../🏪️store/🧪️tests/🧫️fixtures/🧹️folder-event-log-compaction/🔣️.json";
import { appendArchive, eventLogPath, FOLDER_EVENT_COMPACTION_FLOOR_BYTES, readLatestArchive } from "../../🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts";

test("the folder event log stays proportional to its live archives and reads every document back", () => {
  expect(FOLDER_EVENT_COMPACTION_FLOOR_BYTES).toBe(law.floorBytes);
  const folder = mkdtempSync(join(tmpdir(), "semio-event-log-compaction-"));
  try {
    const path = eventLogPath(folder);
    const latest = new Map<string, Uint8Array>();
    for (const [index, step] of law.steps.entries()) {
      const archive = new Uint8Array(step.archiveBytes).fill(index + 1);
      appendArchive(path, step.document, law.schemaName, archive);
      latest.set(step.document, archive);
      expect(statSync(path).size, `step ${index}`).toBe(step.logBytes);
      const live = [...latest.values()].reduce((bytes, held) => bytes + held.length + law.recordFramingBytes, 0);
      expect(statSync(path).size).toBeLessThanOrEqual(Math.max(2 * live, live + law.floorBytes));
      for (const [document, held] of latest) expect(Buffer.from(readLatestArchive(path, document)!).equals(Buffer.from(held)), `${document} after step ${index}`).toBe(true);
    }
    expect(readdirSync(join(folder, ".semio"))).toEqual(["events.semio"]);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
