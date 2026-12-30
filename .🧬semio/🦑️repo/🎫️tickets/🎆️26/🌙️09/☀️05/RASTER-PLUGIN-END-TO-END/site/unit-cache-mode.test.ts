import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { unitCacheWrapperEnvironmentV1, unitCacheModeV1, ensureUnitCacheShimV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import { requirePinnedTestToolV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import cases from "./unit-cache-mode.json";

test("the sealed compiler wrapper and its child use the same local-only mode", () => {
  const oracle = spawnSync(requirePinnedTestToolV1("python"), ["-c", "import json,sys; print(json.dumps(['local' if 'off' in (v['ambient'], v['admitted'].get('SEMIO_UNIT_CACHE_REMOTE')) else 'fleet' for v in json.load(open(sys.argv[1]))]))", fileURLToPath(new URL("./unit-cache-mode.json", import.meta.url))], { encoding: "utf8" });
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row => row.mode));
  const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "uc-"));
  const previous = process.env.SEMIO_UNIT_CACHE_REMOTE;
  try {
    for (const { admitted, ambient, mode } of cases) {
      if (ambient === null) delete process.env.SEMIO_UNIT_CACHE_REMOTE;
      else process.env.SEMIO_UNIT_CACHE_REMOTE = ambient;
      const child = unitCacheWrapperEnvironmentV1(root, admitted);
      expect(unitCacheModeV1({ ...admitted, ...child })).toBe(mode);
      expect(child.SEMIO_UNIT_CACHE_WRAPPER).toBe(ensureUnitCacheShimV1(root, process.execPath, undefined, undefined, undefined, undefined, mode === "local" ? "local" : "fleet"));
    }
  } finally {
    if (previous === undefined) delete process.env.SEMIO_UNIT_CACHE_REMOTE;
    else process.env.SEMIO_UNIT_CACHE_REMOTE = previous;
    rmSync(root, { recursive: true, force: true });
  }
});
