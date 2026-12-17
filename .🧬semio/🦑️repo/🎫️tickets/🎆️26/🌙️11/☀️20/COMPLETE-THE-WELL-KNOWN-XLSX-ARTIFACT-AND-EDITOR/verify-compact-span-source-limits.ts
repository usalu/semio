import { readFile } from "node:fs/promises";
import { join, relative } from "node:path";

const [ticket] = process.argv.slice(2);
const root = process.cwd();
const checker = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts"));
const generated = join(ticket, "🗑️generated");
const stage = join(generated, "pd");
const bases = (await Bun.file(join(stage, "stage.json")).json()).bases;
const overlay = new Map<string, Uint8Array>();
for (const path of Object.keys(bases)) {
  overlay.set(path, await readFile(join(stage, "tree", path)));
}
const base = "🧰️framework/🔨️modules/🎒️pack/🔤️json";
const manifest = join(base, "📦️packages/🦀️rust/Cargo.toml");
const facade = checker.limitsReadCrateV1(root, manifest);
if (facade === undefined) throw new Error(`Missing exact baseline ${manifest}`);
async function read(path: string) {
  return overlay.get(relative(root, path)) ?? readFile(path).catch(() => null);
}
const before = await checker.limitsMeasureCrateV1(root, facade, { read });
if (before === undefined) throw new Error("Missing baseline source closure");
const candidate = join(generated, "compact-spans");
overlay.set(join(base, "🔤️lexer/original-json-value.rs"), await readFile(join(candidate, "original-json-value.rs")));
overlay.set(join(base, "🔤️lexer/original-span-batch.rs"), await readFile(join(candidate, "original-span-batch.rs")));
const after = await checker.limitsMeasureCrateV1(root, facade, { read });
if (after === undefined || !after.members.has(join(base, "🔤️lexer/original-span-batch.rs"))) {
  throw new Error("Compact receipt missing from measured source closure");
}
const summarize = (c: typeof before) => ({
  files: c.physical.files.value,
  bytes: c.physical.bytes.value,
  lines: c.lines,
  excess: checker.limitsExcessV1(facade, c),
});
console.log(JSON.stringify({ before: summarize(before), after: summarize(after) }));
