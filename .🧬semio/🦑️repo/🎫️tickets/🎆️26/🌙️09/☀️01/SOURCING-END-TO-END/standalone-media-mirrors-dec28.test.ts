import { expect, test } from "bun:test";
import { readFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const base = new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/", import.meta.url);
const read = (path: string) => readFileSync(new URL(path, base), "utf8");

test("standalone command mirror mounts its own diagnostics and typed stock owner", () => {
  const file = "✏️editor/🎮️commands/📦️packages/🦀️rust/🦀️.rs";
  const source = read(file);
  expect(source).toContain("CurationSnapshot, ObjectKind, ObjectKindExtra");
  const target = source.match(/#\[path = "([^"]+detail-faults[^"]+)"\]\s*pub mod detail_faults/);
  expect(target).not.toBeNull();
  expect(existsSync(resolve(dirname(fileURLToPath(new URL(file, base))), target![1]))).toBe(true);
  const manifest = read("✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml");
  expect(manifest).toMatch(/semio-s-artifact-sourcing-curation-catalog\s*=/);
});

test("standalone media mirrors use the mounted sparse representation patch", () => {
  const caption = read("🧬️schema/🧬️mutations/💬change-image-caption/🔺️diff/🦀️.rs");
  const placement = read("🧬️schema/🧬️mutations/📍change-representation-placement/🔺️diff/🦀️.rs");
  for (const source of [caption, placement]) {
    expect(source).not.toContain("CurationObjectPatch");
    expect(source).toContain("CurationObjectKindExtraPatchEntry");
  }
  expect(placement).toContain("CurationRepresentationPatch { placement: Some(CurationPlacementSlot { placement }), ..Default::default() }");
});

test("standalone package source mounts and catalog paths exist", () => {
  for (const dir of ["✏️editor/🎮️commands/📦️packages/🦀️rust", "🧬️schema/🧬️mutations/🧊create-representation/📦️packages/🦀️rust"]) {
    const folder = fileURLToPath(new URL(dir + "/", base));
    const manifest = read(dir + "/Cargo.toml");
    const catalog = manifest.match(/semio-s-artifact-sourcing-curation-catalog\s*=\s*\{\s*path\s*=\s*"([^"]+)"/);
    expect(catalog).not.toBeNull();
    expect(existsSync(resolve(folder, catalog![1], "Cargo.toml"))).toBe(true);
    for (const match of read(dir + "/🦀️.rs").matchAll(/#\[path = "(\.\.\/[^"]+)"\]/g)) expect(existsSync(resolve(folder, match[1]))).toBe(true);
  }
});
