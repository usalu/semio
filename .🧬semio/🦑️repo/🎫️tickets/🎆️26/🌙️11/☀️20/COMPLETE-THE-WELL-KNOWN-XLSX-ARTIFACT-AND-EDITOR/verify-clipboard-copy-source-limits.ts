import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";

const [ticket, standard] = process.argv.slice(2);
const root = process.cwd();
const check = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const directory = join(standard, "✏️editor", "📋️clipboard");
const stage = join(ticket, "🗑️generated", "copy-writer");
const manifest = join(standard, "📦️packages", "🦀️rust", "Cargo.toml");
const crate = check.limitsReadCrateV1(root, manifest);
if (crate === undefined) throw new Error(manifest);
const original = await check.limitsMeasureCrateV1(root, crate);
if (original === undefined) throw new Error("Missing XLSX crate source closure");
const measure = (c: typeof original) => ({
  files: c.physical.files.value,
  bytes: c.physical.bytes.value,
  lines: c.lines,
  excess: check.limitsExcessV1(crate, c),
});
const rows = [];
for (const variant of ["local", "peer"]) {
  const sources = new Map([
    [join(directory, "🦀️.rs"), await readFile(join(stage, `${variant}-after.rs`))],
    [join(directory, "copy-packet.rs"), await readFile(join(stage, "copy-packet.rs"))],
  ]);
  const measured = await check.limitsMeasureCrateV1(root, crate, {
    read: (path: string) => Promise.resolve(sources.get(relative(root, path)) ?? readFile(path).catch(() => null)),
  });
  if (measured === undefined || !measured.members.has(join(directory, "copy-packet.rs"))) {
    throw new Error(`Missing exact clipboard module in ${variant} closure`);
  }
  rows.push({variant, ...measure(measured)});
}
console.log(JSON.stringify({crate: crate.name, original: measure(original), variants: rows}));
