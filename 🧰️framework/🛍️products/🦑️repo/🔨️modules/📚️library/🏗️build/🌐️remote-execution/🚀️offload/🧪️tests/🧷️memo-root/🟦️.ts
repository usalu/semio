import { afterAll, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { testPythonV1 } from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import { offloadLinkerIdentityV1 } from "../../🧰️toolchain/🟦️.ts";
import { offloadMemoRootRefusalV1, readOffloadMemoV1, writeOffloadMemoV1 } from "../../🚦️admission/🟦️.ts";
import { checkoutTestMemoRootV1, offloadCheckoutTestV1 } from "../../🔬️checkout-test/🔌️client/🟦️.ts";
import { rustFleetPortV1 } from "../../../../🦀️rust-change/🚦️gate/🟦️.ts";
import { landRemoteFleetV1 } from "../../../../🚉️land/🛰️remote/🟦️.ts";
import vectors from "./🔣️.json" with { type: "json" };

const roots: string[] = [], fresh = (): string => { const root = mkdtempSync(join(tmpdir(), "semio-memo-root-")); roots.push(root); return root; };
afterAll(() => { for (const root of roots) rmSync(root, { recursive: true, force: true }); });

const build = (row: (typeof vectors.cases)[number]): string => {
  const root = fresh();
  for (const marker of row.markers) { const path = join(root, marker); mkdirSync(dirname(path), { recursive: true }); if (marker.endsWith(".json") || marker.endsWith(".toml")) writeFileSync(path, "{}"); else mkdirSync(path, { recursive: true }); }
  return row.absolute ? root : relative(process.cwd(), root);
};

test("the memo guard follows the language-neutral vectors and agrees with the second implementation", () => {
  const result = spawnSync(testPythonV1() ?? "python3", ["-I", fileURLToPath(new URL("./🐍️.py", import.meta.url))], { input: JSON.stringify({ cases: vectors.cases }), encoding: "utf8" });
  expect(result.status, result.stderr).toBe(0);
  const model = JSON.parse(result.stdout) as (string | null)[];
  for (const [index, row] of vectors.cases.entries()) {
    const answer = offloadMemoRootRefusalV1(build(row));
    expect<unknown>(answer ?? null, row.name).toBe(row.refusal);
    expect<unknown>(answer ?? null, row.name).toBe(model[index]!);
  }
});

test("a memo is written into a cache directory and refused loudly for a checkout or a relative path, which stay untouched", () => {
  for (const row of vectors.cases) {
    const root = build(row), before = row.absolute ? readdirSync(root).sort() : [];
    if (row.refusal === null) { writeOffloadMemoV1(root, "reachable", { atMs: 5 }); expect(readOffloadMemoV1(root, "reachable", 6, 100), row.name).toEqual({ atMs: 5 }); continue; }
    expect(() => writeOffloadMemoV1(root, "reachable", { atMs: 5 }), row.name).toThrow(/no cache directory/u);
    expect(existsSync(join(root, "offload-reachable.json")), row.name).toBe(false);
    if (row.absolute) expect(readdirSync(root).sort(), row.name).toEqual(before);
  }
});

test("the linker memo refuses a checkout root as well", () => {
  const checkout = fresh();mkdirSync(join(checkout, ".git"));
  const sysroot = fresh(), bin = join(sysroot, "lib", "rustlib", "x86_64-unknown-linux-gnu", "bin");
  mkdirSync(bin, { recursive: true });writeFileSync(join(bin, "rust-lld"), "x");
  expect(() => offloadLinkerIdentityV1(sysroot, checkout)).toThrow(/no cache directory/u);
  expect(existsSync(join(checkout, "offload-linker.json"))).toBe(false);
});

test("the fleet gates of a rust change and of landing hand the offload the git-ignored cache below the checkout, never the checkout", async () => {
  const checkout = fresh();mkdirSync(join(checkout, ".git"));
  expect(checkoutTestMemoRootV1(checkout)).toBe(join(checkout, ".cache", "f", "offload-test"));
  expect(offloadMemoRootRefusalV1(checkoutTestMemoRootV1(checkout))).toBeUndefined();
  const seen: string[] = [], offload = (async (input: { memoRoot: string }) => { seen.push(input.memoRoot); return { kind: "local", reason: "no-idle-machine", detail: "", seconds: 0 }; }) as unknown as typeof offloadCheckoutTestV1;
  const changeset = { entries: [], bytes: new Map() };
  let clock = 0;
  await landRemoteFleetV1(checkout, {}, { offload, now: () => clock, sleep: async (milliseconds) => { clock += milliseconds; } })({ changeset, gate: { kind: "typecheck", paths: ["a.ts"] }, language: "en" } as never).catch(() => undefined);
  await rustFleetPortV1(checkout, {}, { directories: new Map() } as never, { offload })({ phase: "check", changeset, group: { crates: ["a"], jobs: 1 }, language: "en" } as never).catch(() => undefined);
  expect(seen.length).toBeGreaterThan(0);
  for (const memoRoot of seen) expect(memoRoot).toBe(checkoutTestMemoRootV1(checkout));
});
