import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { cargoRegistrySourcesV1, cargoRegistryHomesV1, fontNoticeV1, licenceVerdictV1, packageNoticeV1, rustCratesV1, wasmTargetV1 } from "../🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { withReleaseNoticeRegistryV1 } from "../🚪️collect/🟦️.ts";
import policy from "../🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import corpus from "./🔣️.json" with { type: "json" };

const write = (root: string, files: Readonly<Record<string, string>>) => { for (const [name, text] of Object.entries(files)) { mkdirSync(dirname(join(root, name)), { recursive: true }); writeFileSync(join(root, name), text); } };
const scratch = async (run: (folder: string) => Promise<void>) => { const folder = mkdtempSync(join(tmpdir(), "semio-notices-")); try { await run(folder); } finally { rmSync(folder, { recursive: true, force: true }); } };

test("the policy follows its schema", () => { expect(validateJsonSchemaSubset(schema, policy)).toEqual([]); });

test("an SPDX expression is judged by its freest known alternative", () => {
  for (const row of corpus.expressions) expect([row.expression, licenceVerdictV1(row.expression) ?? null]).toEqual([row.expression, row.verdict]);
});

test("a target table counts when WebAssembly compiles it", () => {
  for (const row of corpus.targets) expect([row.key, wasmTargetV1(row.key)]).toEqual([row.key, row.wasm]);
});

test("a package without a licence, with an unknown one or without any text is a problem", () => scratch(async folder => {
  const one = (name: string, expression: string, files: Record<string, string> = {}) => { write(folder, Object.fromEntries(Object.entries({ "keep.rs": "", ...files }).map(([file, text]) => [`${name}/${file}`, text]))); return packageNoticeV1({ name, version: "1.0.0", expression, directory: join(folder, name), authors: "" }, undefined); };
  expect((await one("bare", "")).problem).toContain("no licence");
  expect((await one("odd", "Proprietary-1.0")).problem).toContain("unknown licence");
  expect((await one("silent", "Zlib")).problem).toContain("ships no text");
  const free = await one("free", "MIT OR Apache-2.0", { "LICENSE-MIT": "MIT text" });
  expect([free.problem, free.copyleft, free.text!.includes("MIT text")]).toEqual([undefined, false, true]);
  expect((await one("strong", "GPL-3.0-only", { COPYING: "gpl" })).copyleft).toBe(true);
}));

test("only what the wasm build links is listed", () => scratch(async folder => {
  const crate = (name: string, extra = "") => ({ [`registry/${name}-1.0.0/Cargo.toml`]: `[package]\nname = "${name}"\n${extra}` });
  write(folder, {
    "a/Cargo.toml": '[package]\nname = "a"\n[dependencies]\nused = "1"\n[dev-dependencies]\ntester = "1"\n[target.\'cfg(target_os = "macos")\'.dependencies]\napple = "1"\n',
    "Cargo.lock": '[[package]]\nname = "a"\nversion = "0.1.0"\ndependencies = ["used", "tester", "apple"]\n' + ["used", "below", "apple", "tester", "objc"].map(name => `[[package]]\nname = "${name}"\nversion = "1.0.0"\nsource = "registry+x"\n${name === "used" ? 'dependencies = ["below", "objc"]\n' : ""}`).join(""),
    ...crate("used", '[dependencies]\nbelow = "1"\n[target."cfg(windows)".dependencies]\nobjc = "1"\n'), ...crate("below"),
  });
  const sources = new Map(["used", "below"].map(name => [`${name}-1.0.0`, join(folder, `registry/${name}-1.0.0`)]));
  const found = await rustCratesV1(folder, ["a/Cargo.toml"], () => ({ manifests: ["a/Cargo.toml"], absent: [] }), sources);
  expect(found.crates.map(row => row.name)).toEqual(["below", "used"]);
}));

test("a font tells its copyright line", () => {
  const word = (value: number) => [value >> 8, value & 255], long = (value: number) => [...word(value >>> 16), ...word(value & 65535)];
  const text = [..."(c) Ada"].flatMap(letter => [0, letter.charCodeAt(0)]);
  const bytes = new Uint8Array([...long(0x00010000), ...word(1), 0, 0, 0, 0, 0, 0, ...[..."name"].map(letter => letter.charCodeAt(0)), ...long(0), ...long(28), ...long(18 + text.length), ...word(0), ...word(1), ...word(18), ...word(3), ...word(1), ...word(0x409), ...word(0), ...word(text.length), ...word(0), ...text]);
  expect(fontNoticeV1(bytes)).toEqual({ copyright: "(c) Ada", licence: "" });
});

test("managed Cargo home and an explicit home are both searched", () => scratch(async folder => {
  const managed = join(folder, "managed"), explicit = join(folder, "explicit");
  write(folder, { "managed/registry/src/index/managed-1.0.0/Cargo.toml": "", "explicit/registry/src/index/explicit-1.0.0/Cargo.toml": "" });
  const homes = cargoRegistryHomesV1(folder, { CARGO_HOME: explicit });
  expect(homes).toContain(join(repositoryCachePartitionRootDataV1(folder, "rust"), "cargo", "home"));
  const sources = await cargoRegistrySourcesV1([...homes, managed]);
  expect(sources.get("managed-1.0.0")).toBe(join(managed, "registry/src/index/managed-1.0.0"));
  expect(sources.get("explicit-1.0.0")).toBe(join(explicit, "registry/src/index/explicit-1.0.0"));
}));

test("release notices consume the registry inside its held reader", async () => {
  const events: string[] = [], workspace = resolve("fixture-workspace");
  const answer = await withReleaseNoticeRegistryV1(workspace, {} as never, ["component/Cargo.toml"], async home => { events.push("collect:" + home); return "rows"; }, {
    control: () => ({} as never), environment: () => ({}), authority: () => ({ network: { offline: false } } as never),
    store: async (_root, _mode, _control, _environment, body) => { events.push("open"); const result = await body({ environment: { CARGO_HOME: "/owned" }, storage: { recheck: async () => { events.push("recheck"); } } } as never, {} as never); events.push("close"); return result; },
    registry: async (options, _custody, _fetch, body) => { expect(options.home).toBe("/owned"); expect(options.requests[0]!.manifest).toBe(join(workspace, "component/Cargo.toml")); events.push("reader"); const value = await body(); events.push("reader-close"); return value; },
  });
  expect(answer).toBe("rows");
  expect(events).toEqual(["open", "recheck", "reader", "collect:/owned", "reader-close", "recheck", "close"]);
});

test("release refuses to collect when registry readiness is unavailable", async () => {
  let collected = false;
  await expect(withReleaseNoticeRegistryV1(resolve("fixture-workspace"), {} as never, ["component/Cargo.toml"], async () => { collected = true; }, {
    control: () => ({} as never), environment: () => ({}), authority: () => ({ network: { offline: false } } as never),
    store: async (_root, _mode, _control, _environment, body) => body({ environment: { CARGO_HOME: "/owned" }, storage: { recheck: async () => {} } } as never, {} as never),
    registry: async (_options, custody) => { await custody(async () => {}); throw new Error("unreachable"); },
  })).rejects.toThrow("Release Cargo registry readiness is unavailable");
  expect(collected).toBe(false);
});
