/** 👁️ Explains how to restore depth editing while preview objects are hidden. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const app = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const prototype = dirname(app);
const ordinary = readFileSync(app, "utf8");
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const priorPlan = readFileSync(resolve(import.meta.dirname,"🗑️generated/ifc-standalone-r360-plan.json"), "utf8");
assert.equal(sha(priorPlan), "13830071f43edabba98f1aa3d95078b406de66b9dfdd0b23908276feaeb185a1");
const [prior] = JSON.parse(priorPlan).files;
assert.equal(resolve(prior.file), app);
const base = sha(ordinary) === prior.after ? ordinary : (await import("./ifc-standalone-r360-portable.ts")).updates.get(app)!;
assert.equal(sha(base), prior.after);

const eligibility = "const depthIsolation = !!model?.isolation && (columnDepthVisible && columnUnitReady || wallDepthVisible && wallReady);";
const noteVisibility = "columnUnitNote.hidden=!(depthIsolation||columnDepthVisible&&!columnUnitReady||wallDepthVisible&&!wallReady);";
const noteText = ':"Clear isolation to edit extrusion depth."):confirmedColumn?.editScope==="read-only"?';
let revised = base;
const replace = (before: string, after: string) => {
  assert.equal(revised.split(before).length, 2, before);
  revised = revised.replace(before, () => after);
};
replace(eligibility, [
  "const verifiedDepthScope = columnDepthVisible && columnUnitReady || wallDepthVisible && wallReady;",
  "const depthIsolation = verifiedDepthScope && !!model?.isolation;",
  "const depthVisibility = verifiedDepthScope && !!model?.visibility;",
].join("\n"));
replace(noteVisibility, "columnUnitNote.hidden=!(depthIsolation||depthVisibility||columnDepthVisible&&!columnUnitReady||wallDepthVisible&&!wallReady);");
replace(noteText, ':"Clear isolation to edit extrusion depth."):depthVisibility?(locale==="de"?\u0060Wählen Sie „\u0024{labels.de.showHidden}“, um die Extrusionstiefe zu bearbeiten.\u0060:\u0060Choose “\u0024{labels.en.showHidden}” to edit extrusion depth.\u0060):confirmedColumn?.editScope==="read-only"?');

export const updates = new Map([[app, revised]]);
export const plan = [{ file: relative(process.cwd(), app), before: sha(ordinary), after: sha(revised), bytes: Buffer.byteLength(revised) }];
if (import.meta.main) await standaloneReleaseCommand({
  app, html: resolve(prototype, "index.html"), build: resolve(prototype, "build.ts"),
  scope: "ifc-standalone-native-depth-hidden-guidance", updates, plan, planFile: "ifc-standalone-r361-plan.json",
});
