import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inspectCadBrowserModuleV1, requireCadBrowserCopyPathsV1 } from "./adopt-cad-browser-module.ts";
import fixture from "./adopt-cad-browser-module.fixture.json" with { type: "json" };

test("ordinary CAD browser adoption uses the entire independently hashed receipt", async () => {
  const parent = join(import.meta.dir, "../🗑️generated");
  mkdirSync(parent, { recursive: true });
  const directory = mkdtempSync(join(parent, "adopt-"));
  const identity = { ...fixture.identity, profile: "release" as const };
  const receipt = { version: 1, identity, files: fixture.files };
  const inspect = (published: boolean, proof: unknown = receipt) => inspectCadBrowserModuleV1(directory, proof, identity, "unit", published);
  try {
    for (const [name, text] of Object.entries(fixture.payloads)) writeFileSync(join(directory, name), text);
    writeFileSync(join(directory, ".semio-artifact.json"), "{}");
    const result = await inspect(true);
    expect([...result.files.keys()].sort()).toEqual(Object.keys(fixture.payloads).sort());
    await expect(inspect(false)).rejects.toThrow("owner marker");
    await expect(inspect(true, { ...receipt, identity: { ...identity, sourceCutDigest: "a".repeat(64) } })).rejects.toThrow("identity");
    writeFileSync(join(directory, "extra.js"), "extra");
    await expect(inspect(true)).rejects.toThrow("roster");
    rmSync(join(directory, "extra.js"));
    writeFileSync(join(directory, "unit.core.wasm"), "changed");
    await expect(inspect(true)).rejects.toThrow("roster");
    rmSync(join(directory, "unit.core.wasm"));
    await expect(inspect(true, { ...receipt, files: receipt.files.filter(row => row.path !== "unit.core.wasm") })).rejects.toThrow("Required");
  } finally { rmSync(directory, { recursive: true, force: true }); }
});


test("CAD adoption refuses overlong final or scratch paths before copying", () => {
  for (const row of fixture.copyPaths) {
    const roots = [row.roots[0]!, row.roots[1]! + "s".repeat(row.scratchPadding ?? 0)];
    const members = [row.member.repeat(row.padding ?? 1)];
    const check = () => requireCadBrowserCopyPathsV1(roots, members);
    if (row.accepted) expect(check).not.toThrow();
    else expect(check).toThrow("256 UTF-16 code units");
  }
});
