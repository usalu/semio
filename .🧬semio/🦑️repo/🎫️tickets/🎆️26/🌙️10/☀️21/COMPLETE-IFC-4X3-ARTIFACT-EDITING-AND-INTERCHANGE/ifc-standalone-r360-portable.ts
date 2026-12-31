/** 🧭 Explains how to restore depth editing from an isolated native preview. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const app = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const prototype = dirname(app);
const source = readFileSync(app, "utf8");
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
assert.equal(sha(source), "f4bfb777a14cf3ec3614e6b440cba003dc7530e8e1dae2b108a3b9a4bb11b0f3");
const visibility = "columnUnitNote.hidden=!(columnDepthVisible&&!columnUnitReady||wallDepthVisible&&!wallReady);";
const note = 'columnUnitNote.textContent=confirmedColumn?.editScope==="read-only"?';
const descriptions = [
  'if(!depthQuantityNote.hidden)depthInput.setAttribute("aria-describedby",depthQuantityNote.id);',
  'else if(!columnUnitNote.hidden)depthInput.setAttribute("aria-describedby",columnUnitNote.id);',
  'else depthInput.removeAttribute("aria-describedby");',
].join("\n");
let revised = source;
const replace = (before: string, after: string) => {
  assert.equal(revised.split(before).length, 2, before);
  revised = revised.replace(before, () => after);
};
replace(visibility, [
  "const depthIsolation = !!model?.isolation && (columnDepthVisible && columnUnitReady || wallDepthVisible && wallReady);",
  "columnUnitNote.hidden=!(depthIsolation||columnDepthVisible&&!columnUnitReady||wallDepthVisible&&!wallReady);",
].join("\n"));
replace(note, 'columnUnitNote.textContent=depthIsolation?(locale==="de"?"Heben Sie die Isolation auf, um die Extrusionstiefe zu bearbeiten.":"Clear isolation to edit extrusion depth."):confirmedColumn?.editScope==="read-only"?');
replace(descriptions, [
  'const depthDescriptions = [depthQuantityNote, columnUnitNote].filter(note => !note.hidden).map(note => note.id).join(" ");',
  'if (depthDescriptions) depthInput.setAttribute("aria-describedby", depthDescriptions);',
  'else depthInput.removeAttribute("aria-describedby");',
].join("\n"));

export const updates = new Map([[app, revised]]);
export const plan = [{ file: relative(process.cwd(), app), before: sha(source), after: sha(revised), bytes: Buffer.byteLength(revised) }];
if (import.meta.main) await standaloneReleaseCommand({
  app, html: resolve(prototype, "index.html"), build: resolve(prototype, "build.ts"),
  scope: "ifc-standalone-native-depth-isolation-guidance", updates, plan, planFile: "ifc-standalone-r360-plan.json",
});
