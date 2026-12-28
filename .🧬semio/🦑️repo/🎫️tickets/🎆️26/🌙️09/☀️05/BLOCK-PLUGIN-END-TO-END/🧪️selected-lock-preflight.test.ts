import { expect, test } from "bun:test";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { settleSnapshotCargoLocksV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";

test("selected strict settlement refuses the failed cut's missing Hub path before a build", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  const stage = await mkdtemp(join(generated, "lock-preflight-"));
  const missing = "/Users/ueli/.l/3f08/c/3476f9040dd5/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧬️dispatch/📦️packages/🦀️rust/Cargo.toml";
  try {
    expect(await Bun.file(missing).exists()).toBe(false);
    await mkdir(join(stage, "hub"));
    await writeFile(join(stage, "hub", "Cargo.toml"), '[workspace]\nmembers = []\n');
    await writeFile(join(stage, "hub", "Cargo.lock"), 'version = 4\n');
    const calls: string[] = [], events: string[] = [];
    const input = {
      stage, files: ["hub/Cargo.toml", "hub/Cargo.lock"], signal: new AbortController().signal,
      language: "en" as const, memo: false as const,
      scope: { manifests: ["hub/Cargo.toml"], workspaceManifest: () => "hub/Cargo.toml", unresolved: "refuse" as const },
      ensure: async () => { calls.push("resolve"); throw new Error(`path dependency manifest missing: ${missing}`); },
      onEvent: (line: string) => events.push(line),
    };
    await settleSnapshotCargoLocksV1(input);
    expect(events.some(line => line.includes("stays as captured"))).toBe(true);
    let builds = 0;
    await expect((async () => { await settleSnapshotCargoLocksV1({ ...input, strict: true }); builds++; })()).rejects.toThrow("cannot be settled offline");
    expect(builds).toBe(0);
    expect(calls).toEqual(["resolve", "resolve"]);
  } finally { await rm(stage, { recursive: true, force: true }); }
});
