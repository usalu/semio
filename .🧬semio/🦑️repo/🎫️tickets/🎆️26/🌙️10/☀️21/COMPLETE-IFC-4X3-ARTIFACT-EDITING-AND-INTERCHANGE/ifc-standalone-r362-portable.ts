/** 🫥 Retains hidden sibling geometry when loading an earlier-edition selected body. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const app = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const prototype = dirname(app);
const ordinary = readFileSync(app, "utf8");
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const priorPlan = readFileSync(resolve(import.meta.dirname, "🗑️generated/ifc-standalone-r361-plan.json"), "utf8");
assert.equal(sha(priorPlan), "a1b912f391535b7f885acba62c42ba5809b39599ad6faecb0072a924d0708800");
const [prior] = JSON.parse(priorPlan).files;
assert.equal(resolve(prior.file), app);
const base = sha(ordinary) === prior.after ? ordinary : (await import("./ifc-standalone-r361-portable.ts")).updates.get(app)!;
assert.equal(sha(base), prior.after);

let revised = base;
const replace = (before: string, after: string) => {
  assert.equal(revised.split(before).length, 2, before);
  revised = revised.replace(before, () => after);
};
const needs = [
  "function needsSelectedBody(owner:Model,id:string){",
  "  return !owner.productMeshes.has(id)||selectedBodyOutdated(owner,id);",
  "}",
].join("\n");
replace(needs, needs + "\n\n" + [
  "/** 👁️ Allows source preview publication while unrelated objects are hidden. */",
  "function canLoadSelectedBodyInView(owner: Model, id: string): boolean {",
  "  return !owner.isolation && !owner.typePreview && !owner.visibility?.hidden.has(id);",
  "}",
].join("\n"));
replace(
  'selectedPreviewButton.disabled=locked||opening||!model||model.source.edition==="IFC4X3_ADD2"||!model.source.session.canSelectedPreview||!committedEntity||!!model.visibility||!!model.isolation||!!model.typePreview;',
  'selectedPreviewButton.disabled=locked||opening||!model||model.source.edition==="IFC4X3_ADD2"||!model.source.session.canSelectedPreview||!committedEntity||!canLoadSelectedBodyInView(model,committedEntity);',
);
replace(
  'if(!owner||!source||source.edition==="IFC4X3_ADD2"||!view||!id||!needsSelectedBody(owner,id)||owner.visibility||owner.isolation||owner.typePreview)return;',
  [
    'if(!owner||!source||source.edition==="IFC4X3_ADD2"||!view||!id||!needsSelectedBody(owner,id)||!canLoadSelectedBodyInView(owner,id))return;',
    " const visibility = owner.visibility;",
  ].join("\n"),
);
replace(
  "editIdentity===edit&&!owner.visibility&&!owner.isolation&&!owner.typePreview;",
  "editIdentity===edit&&owner.visibility===visibility&&canLoadSelectedBodyInView(owner,id);",
);
replace(
  [
    '  const base=selectedPreviewBases.get(owner)?.base??view,meshes=[...base.meshes,...result.meshes],framing=await frameModel(meshes,control),products=await productMeshes(meshes,control);control.signal.throwIfAborted();if(!fresh())throw Error("ifc.selected.stale");',
    '  selectedPreviewBases.set(owner,{base,product:id,edit});owner.placed={...base,...framing,meshes,findings:[...base.findings,...result.findings]};owner.productMeshes=products;selectedPreviewStatus.textContent=locale==="de"?"Körper geladen.":"Body loaded.";modelStatus();scheduleDraw();',
  ].join("\n"),
  [
    "  const base = selectedPreviewBases.get(owner)?.base ?? view;",
    "  const meshes = [...base.meshes, ...result.meshes];",
    "  const framing = await frameModel(meshes, control);",
    "  const products = await productMeshes(meshes, control);",
    "  const placed = { ...base, ...framing, meshes, findings: [...base.findings, ...result.findings] };",
    "  const filtered = visibility && await applyModelVisibility(placed, products, owner.entities, visibility.hidden, control);",
    "  const nextVisibility = visibility && { hidden: visibility.hidden, view: filtered?.view ?? placed };",
    "  control.signal.throwIfAborted();",
    '  if(!fresh())throw Error("ifc.selected.stale");',
    "  selectedPreviewBases.set(owner, { base, product: id, edit });",
    "  owner.placed = placed;",
    "  owner.productMeshes = products;",
    "  owner.visibility = nextVisibility;",
    '  selectedPreviewStatus.textContent = locale === "de" ? "Körper geladen." : "Body loaded.";',
    "  modelStatus();",
    "  scheduleDraw();",
  ].join("\n"),
);

export const updates = new Map([[app, revised]]);
export const plan = [{ file: relative(process.cwd(), app), before: sha(ordinary), after: sha(revised), bytes: Buffer.byteLength(revised) }];
if (import.meta.main) await standaloneReleaseCommand({
  app, html: resolve(prototype, "index.html"), build: resolve(prototype, "build.ts"),
  scope: "ifc-standalone-selected-body-hidden-siblings", updates, plan, planFile: "ifc-standalone-r362-plan.json",
});
