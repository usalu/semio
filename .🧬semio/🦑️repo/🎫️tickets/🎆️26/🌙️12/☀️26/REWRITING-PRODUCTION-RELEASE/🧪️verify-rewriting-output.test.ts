/** 🧪️ Exercises the release handoff using controlled terminal snapshot verdicts. */
import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

const target = "@semio-tech/framework-os-dev:build-trinity-rewriting-react:release";
const digest = "sha256:" + "a".repeat(64);
const run = "20261228T143913925Z-99949-test";
const steps = [
  `Source snapshot ${digest} is recorded for ${target}; a retry reuses it with --snapshot=last or --snapshot=${digest}.`,
  "Published 1 files of the declared outputs from the snapshot to the live tree (0 stale files removed).",
  `Result is bound to source snapshot ${digest.slice(0, 19)} (root).`,
];
const live = "The 12 files this command used are unchanged on the live tree: the result holds for it.";
const stale = "1 of the 12 files this command used changed on the live tree while it ran (first: workspace.ts): the result describes the snapshot; run again to check the live tree.";
const failed = "Could not verify the command result against the live checkout (read failed).";

test("the handoff requires an unambiguous valid live-source verdict", async () => {
  const script = join(import.meta.dir, "🧪️verify-rewriting-output.ts");
  const managed = join(import.meta.dir, "🗑️generated");
  await mkdir(managed, { recursive: true });
  const workspace = await mkdtemp(join(managed, "verify-"));
  const record = join(workspace, ".cache", "f", "runs", run);
  try {
    await mkdir(record, { recursive: true });
    await writeFile(join(record, "run.json"), JSON.stringify({
      id: run,
      state: "finished",
      exitCode: 0,
      command: `repo run ${target} --source=snapshot --language=en`,
    }));
    for (const verdicts of [[], [stale], [failed], [live, stale]]) {
      await writeFile(join(record, "output.log"), [...steps, ...verdicts].join("\n"));
      const result = Bun.spawnSync([process.execPath, script, run], { cwd: workspace });
      expect(result.exitCode).toBe(1);
      expect(result.stderr.toString()).toContain("The release snapshot lacks a valid live-source verdict");
    }

    await writeFile(join(record, "output.log"), [...steps, live].join("\n"));
    const result = Bun.spawnSync([process.execPath, script, run], { cwd: workspace });
    expect(result.exitCode).toBe(1);
    expect(result.stderr.toString()).toContain("🧾️store-receipt");
    expect(result.stderr.toString()).not.toContain("The release snapshot lacks a valid live-source verdict");
  } finally {
    await rm(workspace, { recursive: true, force: true });
  }
});
