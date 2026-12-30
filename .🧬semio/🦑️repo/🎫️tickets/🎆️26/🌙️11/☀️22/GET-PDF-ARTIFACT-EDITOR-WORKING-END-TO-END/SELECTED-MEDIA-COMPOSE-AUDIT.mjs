// 🧩️ Checks staged textual anchors together in memory; never writes product files.
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const ticket = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END";
const channel = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel";
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const scripts = [
  ["SELECTED-MEDIA-RUST-WIRE-ANCHORS.mjs", "changes", channel],
  ["SELECTED-MEDIA-RUST-CONSTRUCTORS.mjs", "changes", ""],
  ["selected-media-reactor-anchors.mjs", "edits", plugin],
  ["selected-media-result-anchors.mjs", "edits", ""],
  ["SELECTED-MEDIA-EFFECT-ANCHORS.mjs", "changes", ""],
  ["selected-media-ts-anchors.mjs", "changes", ""],
  ["selected-media-handoff-anchors.mjs", "changes", ""],
  ["SELECTED-MEDIA-CHANNEL-V27-ANCHORS.mjs", "changes", ""],
];
const files = new Map(), originals = new Map(), conflicts = [];
for (const [file, binding, base] of scripts) {
  const script = await readFile(join(root, ticket, file), "utf8");
  const expression = new RegExp(`const ${binding}\\s*=\\s*(\\[[\\s\\S]*?\\]);\\n`);
  const match = script.match(expression);
  if (!match) throw Error(`cannot read staged anchors: ${file}`);
  for (const edit of JSON.parse(match[1])) {
    const relative = join(base, edit.f ?? edit.file), target = join(root, relative);
    let text = files.get(target);
    if (edit.create !== undefined) {
      if (text !== undefined) { conflicts.push(`${file}: created target already staged: ${relative}`); continue; }
      try { await readFile(target); conflicts.push(`${file}: created target already exists: ${relative}`); continue; }
      catch (error) { if (error.code !== "ENOENT") throw error; }
      text = edit.create;
    } else if (text === undefined) { text = await readFile(target, "utf8"); originals.set(target, text); }
    if (edit.append !== undefined) text += edit.append;
    else {
      const from = edit.a ?? edit.from, to = edit.b ?? edit.to;
      if (from !== undefined) {
        const count = text.split(from).length - 1, expected = edit.count ?? 1;
        if (count !== expected) { conflicts.push(`${file}: ${relative}: expected ${expected}, found ${count}: ${from.slice(0, 100)}`); continue; }
        text = text.split(from).join(to);
      }
    }
    files.set(target, text);
  }
}
console.log(`audited ${scripts.length} staged scripts across ${files.size} in-memory files; ${conflicts.length} conflicts`);
let lineDelta = 0, byteDelta = 0, count = 0;
for (const [file, text] of files) if (file.startsWith(join(root, channel) + "/") && file.endsWith(".rs") && originals.has(file)) {
  const before = originals.get(file);
  lineDelta += (text.match(/\n/g) ?? []).length - (before.match(/\n/g) ?? []).length;
  byteDelta += Buffer.byteLength(text) - Buffer.byteLength(before);
  count++;
}
console.log(`channel delta: ${lineDelta >= 0 ? "+" : ""}${lineDelta} physical lines, ${byteDelta >= 0 ? "+" : ""}${byteDelta} bytes across ${count} existing Rust files; compare active lines separately`);
if (process.argv.includes("--limits") && conflicts.length === 0) {
  const module = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts")).href);
  const crates = module.limitsCratesOfV1(root, join(channel, "🦀️.rs"));
  const crate = crates.find(item => item.name === "semio-os-channel");
  if (!crate) throw Error("channel crate is absent from limits inventory");
  const read = async file => {
    const staged = files.get(resolve(file));
    if (staged !== undefined) return Buffer.from(staged);
    try { return await readFile(file); } catch (error) { if (error.code === "ENOENT") return null; throw error; }
  };
  const live = await module.limitsMeasureCrateV1(root, crate);
  const staged = await module.limitsMeasureCrateV1(root, crate, { read });
  if (!live || !staged) throw Error("limits could not measure the channel closure");
  console.log(`channel live: ${live.lines} active lines, ${live.physical.bytes.value} bytes; staged: ${staged.lines} active lines, ${staged.physical.bytes.value} bytes; excess: ${module.limitsExcessV1(crate, staged).join(", ") || "none"}`);
}
for (const conflict of conflicts) console.log(conflict);
if (conflicts.length) process.exitCode = 1;
