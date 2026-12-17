import { tmpdir } from "node:os";
import { test, expect } from "bun:test";
import { mkdir, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { jobsIdle } from "../🟦️.ts";

test("refuses work, detached setup, missing ledger, and cancellation", async () => {
  const root = join(process.env.POWER_TEST_ROOT ?? tmpdir(), ".jobs-test-" + process.pid),
    gate = join(root, "gate"),
    prior = process.env.SEMIO_HOST_CAPACITY_DIRECTORY;
  process.env.SEMIO_HOST_CAPACITY_DIRECTORY = gate;
  try {
    const signal = new AbortController();
    expect(await jobsIdle(root, signal.signal)).toBe(false);
    await mkdir(join(gate, "grants"), { recursive: true });
    await mkdir(join(gate, "queue"), { recursive: true });
    expect(await jobsIdle(root, signal.signal)).toBe(true);
    for (const path of [
      join(gate, "grants", "a.json"),
      join(gate, "queue", "a.json"),
      join(root, ".cache", "f", "ready", "running.json"),
    ]) {
      await mkdir(join(path, ".."), { recursive: true });
      await writeFile(path, "{}");
      expect(await jobsIdle(root, signal.signal)).toBe(false);
      await rm(path);
    }
    signal.abort();
    expect(await jobsIdle(root, signal.signal)).toBe(false);
  } finally {
    if (prior === undefined) delete process.env.SEMIO_HOST_CAPACITY_DIRECTORY;
    else process.env.SEMIO_HOST_CAPACITY_DIRECTORY = prior;
    await rm(root, { recursive: true, force: true });
  }
});
