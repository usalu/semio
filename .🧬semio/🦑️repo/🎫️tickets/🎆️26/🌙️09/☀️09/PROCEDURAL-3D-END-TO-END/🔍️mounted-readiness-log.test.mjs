import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { appendFileSync, closeSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, truncateSync } from "node:fs";
import { join } from "node:path";
import cases from "./mounted-readiness-log-cases.json";
import { scanMountedReadyLog } from "./🔍️mounted-launch-policy.mjs";

function withLog(run) {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const dir = mkdtempSync(join(generated, "readiness-log-"));
  const path = join(dir, "wgpu.log");
  const file = openSync(path, "wx+");
  try { run(path, scanMountedReadyLog(file), file); }
  finally { closeSync(file); rmSync(dir, { recursive: true }); }
}

test.each(cases)("recognizes a readiness marker across appended writes %#", ({ chunks, expected }) => {
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT instr(?, 'WGPU browser ready:') > 0 AS ready");
    withLog((path, scan) => {
      let fullLog = "";
      for (const [index, chunk] of chunks.entries()) {
        appendFileSync(path, chunk);
        fullLog += chunk;
        expect(scan()).toBe(expected[index]);
        expect(Boolean(oracle.get(fullLog).ready)).toBe(expected[index]);
      }
    });
  } finally { db.close(); }
});

test("recognizes a marker split by the read buffer", () => {
  withLog((path, scan, file) => {
    const log = "x".repeat(65532) + "WGPU browser ready:";
    appendFileSync(path, log);
    expect(scan()).toBe(true);
    expect(readFileSync(file, "utf8")).toBe(log);
  });
});

test("rejects a truncated owned log even after readiness", () => {
  withLog((path, scan) => {
    appendFileSync(path, "WGPU browser ready:");
    expect(scan()).toBe(true);
    truncateSync(path, 0);
    expect(scan).toThrow("truncated");
  });
});
