/** 🧭️ Explicit edit mappings retain every real source path and companion. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { editRules } from "../🟦️.ts";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts");
const cases = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));

test("real split and multi-path rule tables remain lossless", () => {
  for (const row of cases) {
    const mutations = join(root, row.artifact, "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations");
    const edits = editRules(mutations, process.cwd()).get(row.kind)!;
    expect(edits.map((edit) => edit.path)).toEqual(row.paths);
    expect(edits.every((edit) => edit.source.endsWith(row.source))).toBe(true);
    if (row.kind === "change-member-order") expect(edits[0]).toMatchObject({ rule: "move-item", from: "fromIndex", to: "toIndex" });
    if (row.kind === "change-footing-interface") expect(edits.map((edit) => edit.arguments)).toEqual([[{ argument: "reference", kind: "sibling", value: "baseInterfaceReference" }], [{ argument: "frictionDeg", kind: "sibling", value: "baseInterfaceFrictionDeg" }]]);
  }
});
