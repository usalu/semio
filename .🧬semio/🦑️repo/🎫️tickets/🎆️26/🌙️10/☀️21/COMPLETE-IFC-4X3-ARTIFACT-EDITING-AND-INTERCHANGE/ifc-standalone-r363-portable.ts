/** 👁️ Restores an individual hidden selection when its temporary body has left the preview. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const app = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const prototype = dirname(app);
const ordinary = readFileSync(app, "utf8");
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const priorPlan = readFileSync(resolve(import.meta.dirname, "🗑️generated/ifc-standalone-r362-plan.json"), "utf8");
assert.equal(sha(priorPlan), "df1061d3278555b40790149b8c6874be56598041cb7dc61438d499ade6d216c9");
const [prior] = JSON.parse(priorPlan).files;
assert.equal(resolve(prior.file), app);
const base = sha(ordinary) === prior.after ? ordinary : (await import("./ifc-standalone-r362-portable.ts")).updates.get(app)!;
assert.equal(sha(base), prior.after);

let revised = base;
const replace = (before: string, after: string) => {
  assert.equal(revised.split(before).length, 2, before);
  revised = revised.replace(before, () => after);
};
replace(
  '!!model.isolation || !(model.productMeshes.has(entity.value) || selected?.typeName === "IFCGRID");',
  '!!model.isolation || !(hidden || model.productMeshes.has(entity.value) || selected?.typeName === "IFCGRID");',
);
replace(
  [
    '  void operate("changingVisibility", async control => {',
    '    const visibility = await applyModelVisibility(current.placed, current.productMeshes, current.entities, requested, control);',
    '    control.signal.throwIfAborted();',
    '    current.visibility = visibility;',
  ].join("\n"),
  [
    '  void operate("changingVisibility", async control => {',
    '    const placed = current.placed;',
    '    const filtered = await applyModelVisibility(placed, current.productMeshes, current.entities, requested, control);',
    '    control.signal.throwIfAborted();',
    '    if (model !== current || current.source !== source || current.placed !== placed) return;',
    '    current.visibility = requested.size ? { hidden: requested, view: filtered?.view ?? placed } : undefined;',
  ].join("\n"),
);
export const updates = new Map([[app, revised]]);
export const plan = [{ file: relative(process.cwd(), app), before: sha(ordinary), after: sha(revised), bytes: Buffer.byteLength(revised) }];
if (import.meta.main) await standaloneReleaseCommand({
  app, html: resolve(prototype, "index.html"), build: resolve(prototype, "build.ts"),
  scope: "ifc-standalone-show-absent-selected-body", updates, plan, planFile: "ifc-standalone-r363-plan.json",
});
