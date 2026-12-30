import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import changes from "./ifc-early-worker-utf8-plan.json";

const base = resolve(process.env.IFC_EDITION_SOURCE_WORKER!, "..");
const hash = (text: string) => createHash("sha256").update(text).digest("hex");
export const updates = new Map<string, string>();
for (const item of changes) {
  const path = resolve(base, item.key);
  let source = readFileSync(path, "utf8");
  assert.equal(hash(source), item.sha, path);
  for (const [before, after, count = 1] of item.edits as [string, string, number?][]) {
    assert.equal(source.split(before).length, count + 1, before);
    source = source.replaceAll(before, after);
  }
  if (item.drop) {
    const start = source.indexOf(item.drop[0]!);
    const end = source.indexOf(item.drop[1]!);
    assert.ok(start >= 0 && end > start);
    source = source.slice(0, start) + source.slice(end);
  }
  updates.set(path, source);
  console.log(JSON.stringify({ file: item.key, sha256: hash(source) }));
}
Bun.plugin({
  name: "test earlier IFC byte decode candidate",
  setup(builder) {
    const syntax = ".*+?^$|{}()[]\\";
    const paths = [...updates.keys()].map(path => [...path].map(char => syntax.includes(char) ? "\\" + char : char).join(""));
    builder.onLoad({ filter: new RegExp("^(?:" + paths.join("|") + ")$") }, args => ({
      contents: updates.get(resolve(args.path))!, loader: "ts",
    }));
  },
});
