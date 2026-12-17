import { readFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";

const [ticket, standard] = process.argv.slice(2);
const root = process.cwd();
const check = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const generated = join(ticket, "🗑️generated");
const stage = join(generated, "workbook-edit-owner");
const items: Record<string, { candidate: string }> = await Bun.file(join(stage, "paths.json")).json();
const overlay = new Map<string, Uint8Array>();
for (const [path, { candidate }] of Object.entries(items)) {
  overlay.set(join(...path.split("/")), await readFile(join(stage, candidate)));
}
const editor = join(standard, "✏️editor");
const clipboard = join(editor, "📋️clipboard");
const path = join(standard, "📦️packages/🦀️rust/Cargo.toml");
const base = check.limitsReadCrateV1(root, path);
if (base === undefined) throw new Error(path);
for (const [source, candidate] of [["🦀️.rs", "local-after.rs"], ["copy-packet.rs", "copy-packet.rs"]]) {
  overlay.set(join(clipboard, source), await readFile(join(generated, "copy-writer", candidate)));
}
async function read(path: string) {
  return overlay.get(relative(root, path)) ?? readFile(path).catch(() => null);
}
const manifest = join(editor, "🧭️edit-rules/📦️packages/🦀️rust/Cargo.toml");
const bytes = overlay.get(manifest);
if (bytes === undefined) throw new Error(manifest);
const parsed = Bun.TOML.parse(new TextDecoder().decode(bytes)) as {
  package: { name: string };
  lib: { path: string };
  dependencies: Record<string, unknown>;
};
const library = resolve(root, dirname(manifest), parsed.lib.path);
const leaf = {
  name: parsed.package.name,
  manifest,
  entries: [{ kind: "lib" as const, path: library }, { kind: "lib-test" as const, path: library }],
  boundary: check.limitsBoundaryV1(undefined),
  features: [],
  dependencies: Object.keys(parsed.dependencies).length,
};
const expected = [join(editor, "🧭️edit-rules/🦀️.rs"), join(editor, "🎮️commands/workbook.rs")];
const rows = [];
for (const [platform, architecture] of [["darwin", "arm64"], ["linux", "x64"], ["win32", "x64"]] as const) {
  for (const crate of [base, leaf]) {
    const measured = await check.limitsMeasureCrateV1(root, crate, { read, platform, architecture });
    if (measured === undefined) throw new Error(crate.name);
    for (const source of expected) {
      if (measured.members.has(source) !== (crate === leaf)) throw new Error(`Wrong ownership of ${source}`);
    }
    const excess = check.limitsExcessV1(crate, measured);
    if (crate === leaf && excess.length !== 0) throw new Error(`Workbook edit leaf exceeds ${excess}`);
    rows.push({platform, crate: crate.name, files: measured.physical.files.value,
      bytes: measured.physical.bytes.value, lines: measured.lines, excess});
  }
}
console.log(JSON.stringify(rows));
