/** 🧰 Load only two exact draft modules into the scratch Bun regression process. */
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {dirname, join, relative, resolve} from "node:path";
import {plugin} from "bun";

const digest = (text: string) => createHash("sha256").update(text).digest("hex");
const directory = import.meta.dir;
const conflictGate = process.env.SEMIO_HOLD_TEST_EGRESS === "1";
const patch = readFileSync(join(directory, conflictGate ? "🗑️generated/hold-v4-egress.patch" : "publication-hold-typescript-v3.patch"), "utf8");
const expectedPatch = conflictGate ? "362c47dccceb80b26ee24362db3d8feeba6dfb01664a579ce42f945a5fe4cc0e" : "05ddd6fa56381144ef6ee34c4a737d80cc7f1a918b25d1f88b7e68271e5c25b9";
if (digest(patch) !== expectedPatch) throw Error("unexpected hold draft patch digest");
let root = directory;
while (!existsSync(join(root, ".git"))) {
  const parent = dirname(root);
  if (parent === root) throw Error("repository root unavailable");
  root = parent;
}
const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica";
const allowed = new Set([join(base, "🟦️.ts"), join(base, "🧬️schema/🔣️.json")]);
const targetCount = conflictGate ? 3 : 2;
if (conflictGate) allowed.add(join(base, "🛬️materialise/🟦️.ts"));
const handoff = new Map<string, {original: string, patched: string}>();
const linesOf = (text: string) => text.match(/[^\n]*\n|[^\n]+$/gu) ?? [];
const header = /^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/u;

for (const section of patch.split(/(?=^--- a\/)/mu).filter(Boolean)) {
  const [before, after, ...lines] = linesOf(section);
  const filename = before?.slice(6).trimEnd();
  if (!filename || !allowed.delete(filename) || after !== `+++ b/${filename}\n`) throw Error("unexpected patch target");
  const path = resolve(root, filename);
  if (relative(root, path) !== filename) throw Error("unexpected source path");
  const original = readFileSync(path, "utf8");
  const source = linesOf(original);
  const replacement: string[] = [];
  let previous = 0;
  let index = 0;
  while (index < lines.length) {
    const match = header.exec(lines[index++]);
    if (!match) throw Error("invalid patch header");
    const [, position, oldCount = "1", , newCount = "1"] = match;
    const start = Number(position) - 1;
    if (start < previous) throw Error("overlapping patch hunks");
    const removed: string[] = [], inserted: string[] = [];
    while (index < lines.length && !header.test(lines[index])) {
      const row = lines[index++];
      const sign = row[0];
      if (sign !== " " && sign !== "-" && sign !== "+") throw Error("unexpected patch row");
      if (sign !== "+") removed.push(row.slice(1));
      if (sign !== "-") inserted.push(row.slice(1));
    }
    const end = start + Number(oldCount);
    if (removed.length !== Number(oldCount) || inserted.length !== Number(newCount) || removed.join("") !== source.slice(start, end).join("")) throw Error(`source context changed at ${filename}:${position}`);
    replacement.push(...source.slice(previous, start), ...inserted);
    previous = end;
  }
  replacement.push(...source.slice(previous));
  handoff.set(path, {original: digest(original), patched: replacement.join("")});
}
if (allowed.size || handoff.size !== targetCount) throw Error("incomplete hold draft patch");

plugin({
  name: "scratch publication hold regression",
  setup(builder) {
    builder.onLoad({filter: /\/🔁️replica\/(?:🟦️\.ts|🛬️materialise\/🟦️\.ts|🧬️schema\/🔣️\.json)$/u}, ({path}) => {
      const module = handoff.get(path);
      if (!module) return;
      if (digest(readFileSync(path, "utf8")) !== module.original) throw Error("source changed after scratch patch validation");
      console.log(`Scratch module ${relative(root, path)} source ${module.original} overlay ${digest(module.patched)}`);
      if (path.endsWith(".json")) return {contents: `export default ${JSON.stringify(JSON.parse(module.patched))};`, loader: "js"};
      return {contents: module.patched, loader: "ts"};
    });
  },
});
