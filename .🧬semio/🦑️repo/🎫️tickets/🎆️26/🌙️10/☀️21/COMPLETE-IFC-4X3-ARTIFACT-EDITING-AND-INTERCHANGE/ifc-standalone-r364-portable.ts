/** 📦 Composes the owned selected-body and retained IFC2X3 editing changes. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { updates as visibility } from "./ifc-standalone-r363-portable.ts";
import { updates as heldLabel } from "./native-private-label-r363-package.ts";
import { r363OwnedUpdates } from "./ifc-keyboard-r363-owned-overlay.ts";
import { standaloneReleaseCommand } from "./ifc-standalone-release-command.ts";

const app = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const prototype = dirname(app);
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const base = visibility.get(app)!;
assert.equal(sha(base), "5f60816d8951c4a83e4297f72a02bf66e901ff34406b4509580a0d852682c985");
const owner = r363OwnedUpdates();
let revised = owner.get(app)!;
const anchor = '  canEditReportedQuantity:model?.source.edition==="IFC2X3",';
assert.equal(base.split(anchor).length, 2);
assert.equal(revised.split(anchor).length, 2);
const labelled = heldLabel.get(app)!;
const offset = base.indexOf(anchor);
const insertion = labelled.slice(offset, offset + labelled.length - base.length);
assert.ok(insertion.length);
assert.equal(labelled, base.slice(0, offset) + insertion + base.slice(offset));
revised = revised.replace(anchor, () => insertion + anchor);

const before = [
  '    if (moved || model !== current || current.source !== source || committedEntity !== selected || operation || document.activeElement !== document.body) return;',
  '    const target = origin.isConnected && !origin.disabled && !origin.hidden ? origin : !hideSelection.disabled ? hideSelection : canvas;',
].join("\n");
assert.equal(revised.split(before).length, 2);
revised = revised.replace(before, [
  '    const active = document.activeElement;',
  '    if (moved || model !== current || current.source !== source || committedEntity !== selected || operation || (active !== document.body && active !== origin)) return;',
  '    const restoreOrigin = origin.isConnected && !origin.disabled && !origin.hidden;',
  '    const bodyAvailable = origin === hideSelection && !selectedPreviewButton.disabled && !selectedPreviewButton.hidden;',
  '    const target = restoreOrigin ? origin : bodyAvailable ? selectedPreviewButton : !hideSelection.disabled ? hideSelection : canvas;',
].join("\n"));

export const updates = new Map(heldLabel);
for (const [file, text] of owner) {
  if (file === app) continue;
  assert.ok(!updates.has(file), file);
  updates.set(file, text);
}
updates.set(app, revised);
export const plan = [...updates].map(([file, text]) => ({
  file: relative(process.cwd(), file),
  before: existsSync(file) ? sha(readFileSync(file, "utf8")) : null,
  after: sha(text),
  bytes: Buffer.byteLength(text),
}));
if (import.meta.main) await standaloneReleaseCommand({
  app, html: resolve(prototype, "index.html"), build: resolve(prototype, "build.ts"),
  scope: "ifc-standalone-owned-preview-and-retained-label", updates, plan, planFile: "ifc-standalone-r364-plan.json",
});
