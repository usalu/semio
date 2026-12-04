import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { wardenProcessStoppedV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import { publishWardenPauseV1, readWardenPauseV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";
import cases from "./warden-pause-process-vectors.json";
import wardenSchema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json";

test("active pauses require a stopped live member and completed pauses retain their elapsed time", () => {
  const parent = join(import.meta.dir, "🗑️generated");
  mkdirSync(parent, { recursive: true });
  const directory = mkdtempSync(join(parent, "warden-pause-"));
  const database = new Database(":memory:", { strict: true });
  try {
    const oracle = database.query("SELECT CASE WHEN @subject AND @private_file AND ((@resumed IS NULL AND @stopped AND @warden AND @authority) OR @resumed BETWEEN 1000 AND 1200) THEN 1 ELSE 0 END AS accepted");
    const subject = { pid: 101, start: "subject" }, warden = { pid: 102, start: "warden" };
    let sampled = false;
    expect(readWardenPauseV1(directory, subject, 1200, () => { sampled = true; return subject.start; }, () => false)).toBeUndefined();
    expect(sampled).toBe(false);
    const lock = join(directory, wardenSchema.definitions.Policy.const.lockFile);
    for (const row of cases) {
      rmSync(lock, { force: true });
      if (row.authority) writeFileSync(lock, JSON.stringify(warden), { mode: 0o600 });
      publishWardenPauseV1(directory, { version: 1, subject, warden, suspendedAtMs: 1000, ...(row.resumedAt === null ? {} : { resumedAtMs: row.resumedAt }) }, (file, value) => {
        writeFileSync(file, value, { mode: 0o600 });
        chmodSync(file, row.privateFile ? 0o600 : 0o644);
      });
      const start = (pid) => pid === subject.pid ? (row.subjectMatches ? subject.start : "reused") : (row.wardenMatches ? warden.start : "retired");
      const result = readWardenPauseV1(directory, subject, 1200, start, () => row.stopped);
      const independent = oracle.get({ subject: Number(row.subjectMatches), warden: Number(row.wardenMatches), stopped: Number(row.stopped), authority: Number(row.authority), private_file: Number(row.privateFile), resumed: row.resumedAt }).accepted === 1;
      expect(independent, row.name).toBe(row.expected);
      expect(result !== undefined, row.name).toBe(process.platform !== "win32" && independent);
    }
    expect(wardenProcessStoppedV1(process.pid)).toBe(false);
  } finally { database.close(); rmSync(directory, { force: true, recursive: true }); }
});
