import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { fontNoticeV1, licenceVerdictV1, packageNoticeV1, rustCratesV1, wasmTargetV1 } from "../🟦️.ts";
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
