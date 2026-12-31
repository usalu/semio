import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { chmodSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const digest = (body: string | Buffer) => createHash("sha256").update(body).digest("hex");
const directory = resolve(import.meta.dirname, "🗑️generated");
const [receiptName, expectedPin, moduleName, mode] = process.argv.slice(2);
assert.match(receiptName ?? "", /^ifc-(?:earlier-(?:property-[a-z-]+|(?:scalar|text)-r[0-9]+)|revolve-r[0-9]+-v[0-9]+|diagnostic-navigation-r[0-9]+(?:-v[0-9]+)?|interchange-safety-r[0-9]+|standalone-r[0-9]+)-plan\.json$/u);
assert.match(expectedPin ?? "", /^[0-9a-f]{64}$/u);
assert.ok(mode === undefined || mode === "--apply");
const receiptBytes = readFileSync(join(directory, receiptName!));
assert.equal(digest(receiptBytes), expectedPin);
const receipt = JSON.parse(receiptBytes.toString("utf8"));
assert.equal(receipt.version, 1);
const releaseModules = new Map<string, string>([
  ["ifc4x3-partial-revolve-preview","ifc-revolve-portable.ts"],
  ["ifc-diagnostic-entity-navigation","ifc-diagnostic-navigation-portable.ts"],
  ["ifc-standalone-interchange-safety","ifc-interchange-safety-portable.ts"],
  ["ifc-standalone-navigation-interchange","ifc-standalone-r164-portable.ts"],
  ["ifc-standalone-selection-and-revolve","ifc-standalone-r165-portable.ts"],
  ["ifc-standalone-drafts-and-diagnostic-replay","ifc-standalone-r166-portable.ts"],
  ["ifc-standalone-specialized-drafts","ifc-standalone-r167-portable.ts"],
  ["ifc-standalone-replacement-and-polygonal-types","ifc-standalone-r168-portable.ts"],
  ["ifc-standalone-fitted-latest-frames","ifc-standalone-r169-portable.ts"],
  ["ifc-standalone-inspector-unload","ifc-standalone-r170-portable.ts"],
  ["ifc-standalone-fit-and-extruded-types","ifc-standalone-r171-portable.ts"],
  ["ifc-standalone-revolved-types","ifc-standalone-r172-portable.ts"],
  ["ifc-standalone-faceted-types","ifc-standalone-r173-portable.ts"],
  ["ifc-standalone-csg-types","ifc-standalone-r174-portable.ts"],
  ["ifc-standalone-boolean-types-and-sections","ifc-standalone-r175-portable.ts"],
  ["ifc-standalone-type-measurement","ifc-standalone-r176-portable.ts"],
  ["ifc-standalone-duplicate-drafts","ifc-standalone-r177-portable.ts"],
  ["ifc-standalone-submitted-forms","ifc-standalone-r178-portable.ts"],
  ["ifc-standalone-straight-swept-disks","ifc-standalone-r179-portable.ts"],
  ["ifc-standalone-fast-sections","ifc-standalone-r180-portable.ts"],
  ["ifc-standalone-type-cache","ifc-standalone-r181-portable.ts"],
  ["ifc-standalone-locale-drafts","ifc-standalone-r182-portable.ts"],
  ["ifc-standalone-pan-selection","ifc-standalone-r183-portable.ts"],
  ["ifc-standalone-paced-progress","ifc-standalone-r184-portable.ts"],
  ["ifc-standalone-modal-drop","ifc-standalone-r185-portable.ts"],
  ["ifc-standalone-measure-properties","ifc-standalone-r186-portable.ts"],
  ["ifc-standalone-type-properties","ifc-standalone-r187-portable.ts"],
  ["ifc-standalone-ellipse-profiles","ifc-standalone-r188-portable.ts"],
  ["ifc-standalone-surface-edges","ifc-standalone-r189-portable.ts"],
  ["ifc-standalone-hollow-rectangle","ifc-standalone-r190-portable.ts"],
  ["ifc-standalone-hollow-circle","ifc-standalone-r193-portable.ts"],
  ["ifc-standalone-l-profile","ifc-standalone-r194-portable.ts"],
  ["ifc-standalone-logical-properties","ifc-standalone-r195-portable.ts"],
  ["ifc-standalone-scalar-source","ifc-standalone-r197-portable.ts"],
  ["ifc-standalone-scalar-export-proof","ifc-standalone-r199-portable.ts"],
  ["ifc-standalone-u-profile","ifc-standalone-r200-portable.ts"],
  ["ifc-standalone-preview-capture-and-snap","ifc-standalone-r204-portable.ts"],
  ["ifc-standalone-t-profile-and-safe-snapping","ifc-standalone-r205-portable.ts"],
  ["ifc-standalone-rounded-t-profile","ifc-standalone-r206-portable.ts"],
  ["ifc-standalone-terrain-preview-repair","ifc-standalone-r207-portable.ts"],
  ["ifc-standalone-native-logical-and-reference-axes","ifc-standalone-r210-portable.ts"],
  ["ifc-standalone-composite-profile-and-author-paste","ifc-standalone-r212-portable.ts"],
  ["ifc-standalone-three-arc-profile","ifc-standalone-r214-portable.ts"],
  ["ifc-standalone-ellipse-sector-profile","ifc-standalone-r216-portable.ts"],
  ["ifc-standalone-inspector-width-and-ellipse-recovery","ifc-standalone-r217-portable.ts"],
  ["ifc-standalone-geometry-progress-and-property-unset","ifc-standalone-r218-portable.ts"],
  ["ifc-standalone-linear-placement-and-source-fence","ifc-standalone-r219-portable.ts"],
  ["ifc-standalone-inspector-control-order","ifc-standalone-r220-portable.ts"],
  ["ifc-standalone-round-column-height","ifc-standalone-r221-portable.ts"],
  ["ifc-standalone-circular-reference-axes","ifc-standalone-r222-portable.ts"],
  ["ifc-standalone-opening-refinement-and-material-ownership","ifc-standalone-r223-portable.ts"],
  ["ifc-standalone-refinement-view-and-focus","ifc-standalone-r224-portable.ts"],
  ["ifc-standalone-round-column-radius","ifc-standalone-r225-portable.ts"],
  ["ifc-standalone-shell-based-surfaces","ifc-standalone-r226-portable.ts"],
  ["ifc-standalone-native-draft-blur","ifc-standalone-r227-portable.ts"],
  ["ifc-standalone-round-column-creation","ifc-standalone-r228-portable.ts"],
  ["ifc-standalone-quantity-and-progress","ifc-standalone-r229-portable.ts"],
  ["ifc-standalone-hollow-column-height","ifc-standalone-r230-portable.ts"],
  ["ifc-standalone-ifc4-real-inspection","ifc-standalone-r231-portable.ts"],
  ["ifc-standalone-si-quantities-and-schema-paths","ifc-standalone-r232-portable.ts"],
  ["ifc-standalone-quantity-display-and-cancel-focus","ifc-standalone-r233-portable.ts"],
  ["ifc-standalone-early-real-and-frame-focus","ifc-standalone-r234-portable.ts"],
  ["ifc-standalone-modal-history-keys","ifc-standalone-r235-portable.ts"],
  ["ifc-standalone-ifc2x3-measured-properties","ifc-standalone-r236-portable.ts"],
  ["ifc-standalone-selected-swept-directrix","ifc-standalone-r237-portable.ts"],
  ["ifc-standalone-directrix-keyboard-focus","ifc-standalone-r238-portable.ts"],
  ["ifc-standalone-preview-frame-recovery","ifc-standalone-r239-portable.ts"],
  ["ifc-standalone-ifc2x3-positive-length-edit","ifc-standalone-r240-portable.ts"],
  ["ifc-standalone-indexed-straight-and-inspect-focus","ifc-standalone-r241-portable.ts"],
  ["ifc-standalone-road-seam-and-edit-focus","ifc-standalone-r242-portable.ts"],
  ["ifc-standalone-ifc2x3-count-edit","ifc-standalone-r243-portable.ts"],
  ["ifc-standalone-earlier-local-decimal","ifc-standalone-r244-portable.ts"],
  ["ifc-standalone-ifc2x3-rounded-i-profile","ifc-standalone-r245-portable.ts"],
  ["ifc-standalone-ifc4x3-local-decimal","ifc-standalone-r246-portable.ts"],
  ["ifc-standalone-ifc4x3-property-paging-focus","ifc-standalone-r247-portable.ts"],
  ["ifc-standalone-navigation-paging-focus","ifc-standalone-r248-portable.ts"],
  ["ifc-standalone-ifc2x3-identity-measurement","ifc-standalone-r249-portable.ts"],
  ["ifc-standalone-type-search-work","ifc-standalone-r250-portable.ts"],
  ["ifc-standalone-ifc2x3-measurement-scan","ifc-standalone-r251-portable.ts"],
  ["ifc-standalone-ifc2x3-identifier-local-copy","ifc-standalone-r252-portable.ts"],
  ["ifc-isolation-section","ifc-standalone-r253-portable.ts"],
  ["ifc-standalone-grid-axes","ifc-standalone-r254-portable.ts"],
  ["ifc-standalone-local-copies-and-viewport-focus","ifc-standalone-r255-portable.ts"],
  ["ifc-standalone-axis-cache-and-geometry-focus","ifc-standalone-r256-portable.ts"],
  ["ifc-standalone-grid-visible-fit-and-multimember","ifc-standalone-r257-portable.ts"],
  ["ifc-standalone-property-create-focus","ifc-standalone-r258-portable.ts"],
  ["ifc-standalone-property-edit-focus-and-grid-pick","ifc-standalone-r259-portable.ts"],
  ["ifc-standalone-ifc4-private-identifier","ifc-standalone-r260-portable.ts"],
  ["ifc-standalone-authored-grid-labels","ifc-standalone-r261-portable.ts"],
  ["ifc-standalone-noop-and-axis-carriers","ifc-standalone-r262-portable.ts"],
  ["ifc-standalone-grid-focus-and-scalar-noop","ifc-standalone-r263-portable.ts"],
  ["ifc-standalone-grid-measurement","ifc-standalone-r264-portable.ts"],
  ["ifc-standalone-history-draft-protection","ifc-standalone-r265-portable.ts"],
  ["ifc-standalone-mixed-grid-measurement","ifc-standalone-r266-portable.ts"],
  ["ifc-standalone-scalar-noop-name","ifc-standalone-r267-portable.ts"],
  ["ifc-standalone-fit-visible-grids","ifc-standalone-r268-portable.ts"],
  ["ifc-standalone-create-property-keep-drafts","ifc-standalone-r269-portable.ts"],
  ["ifc-standalone-opening-keep-text","ifc-standalone-r270-portable.ts"],
  ["ifc-standalone-opening-protect-drafts","ifc-standalone-r271-portable.ts"],
  ["ifc-standalone-grid-tag-authoring","ifc-standalone-r272-portable.ts"],
  ["ifc-standalone-ifc4-exact-count","ifc-standalone-r273-portable.ts"],
  ["ifc-standalone-history-large-drafts","ifc-standalone-r274-portable.ts"],
  ["ifc-standalone-grid-visibility","ifc-standalone-r275-portable.ts"],
  ["ifc-standalone-grid-isolation","ifc-standalone-r276-portable.ts"],
  ["ifc-standalone-ifc4-exact-ratio","ifc-standalone-r277-portable.ts"],
  ["ifc-standalone-grid-tag-index","ifc-standalone-r278-portable.ts"],
  ["ifc-standalone-collinear-grid-axes","ifc-standalone-r279-portable.ts"],
  ["ifc-standalone-grid-keyboard-guidance","ifc-standalone-r280-portable.ts"],
  ["ifc-standalone-ifc4-signed-length","ifc-standalone-r281-portable.ts"],
  ["ifc-standalone-grid-and-draft-retry","ifc-standalone-r282-portable.ts"],
  ["ifc-standalone-ifc4-signed-area","ifc-standalone-r283-portable.ts"],
  ["ifc-standalone-ifc4-signed-volume","ifc-standalone-r284-portable.ts"],
  ["ifc-standalone-step-preview-and-angle","ifc-standalone-r285-portable.ts"],
  ["ifc-standalone-sectioned-solid-and-thermal","ifc-standalone-r286-portable.ts"],
  ["ifc-standalone-sectioned-type-and-temperature","ifc-standalone-r287-portable.ts"],
  ["ifc-standalone-rectangular-sections","ifc-standalone-r288-portable.ts"],
  ["ifc-standalone-sectioned-directrix","ifc-standalone-r289-portable.ts"],
  ["ifc-standalone-worker-batches-and-kelvin","ifc-standalone-r290-portable.ts"],
  ["ifc-standalone-bounded-worker-view","ifc-standalone-r291-portable.ts"],
  ["ifc-standalone-gradient-sections","ifc-standalone-r292-portable.ts"],
  ["ifc-standalone-native-celsius","ifc-standalone-r293-portable.ts"],
  ["ifc-standalone-section-station-authoring","ifc-standalone-r294-portable.ts"],
  ["ifc-standalone-indexed-sweeps","ifc-standalone-r295-portable.ts"],
  ["ifc-standalone-gradient-station-authoring","ifc-standalone-r296-portable.ts"],
  ["ifc-standalone-gradient-and-mass","ifc-standalone-r297-portable.ts"],
  ["ifc-standalone-intermediate-and-disk-radius","ifc-standalone-r299-portable.ts"],
  ["ifc-standalone-intermediate-selection-custody","ifc-standalone-r300-portable.ts"],
  ["ifc-standalone-type-label-and-fixed-reference","ifc-standalone-r302-portable.ts"],
  ["ifc-standalone-fixed-reference-station","ifc-standalone-r303-portable.ts"],
  ["ifc-standalone-fixed-reference-history","ifc-standalone-r304-portable.ts"],
  ["ifc-standalone-hvac-seam-normals","ifc-standalone-r305-portable.ts"],
  ["ifc-standalone-quantity-length-and-hvac","ifc-standalone-r306-portable.ts"],
  ["ifc-standalone-reported-area-volume","ifc-standalone-r307-portable.ts"],
  ["ifc-standalone-terrain-separation","ifc-standalone-r308-portable.ts"],
  ["ifc-standalone-viewport-culling","ifc-standalone-viewport-culling-portable.ts"],
  ["ifc-standalone-ifc2x3-direct-material","ifc-standalone-r310-portable.ts"],
  ["ifc-standalone-structural-startup-recovery","ifc-standalone-r311-portable.ts"],
  ["ifc-standalone-ifc4-type-material","ifc-standalone-r312-portable.ts"],
  ["ifc-standalone-ifc4-inherited-material","ifc-standalone-r313-portable.ts"],
  ["ifc-standalone-inherited-material-and-focus","ifc-standalone-r314-portable.ts"],
  ["ifc-standalone-ifc4-shared-type-material","ifc-standalone-r315-portable.ts"],
  ["ifc-standalone-direct-occurrence-and-draft-camera","ifc-standalone-r317-portable.ts"],
  ["ifc-standalone-advanced-boundary-and-clean-draft","ifc-standalone-r318-portable.ts"],
  ["ifc-standalone-layer-usage-and-open-space","ifc-standalone-r319-portable.ts"],
  ["ifc-standalone-layer-usage-space-and-material-focus","ifc-standalone-r320-portable.ts"],
  ["ifc-standalone-ifc2x3-layer-and-material-paging","ifc-standalone-r321-portable.ts"],
  ["ifc-standalone-i-profile-material-dimensions","ifc-standalone-r322-portable.ts"],
  ["ifc-standalone-cube-boundary-and-type-material","ifc-standalone-r323-portable.ts"],
  ["ifc-standalone-offline-shell","ifc-standalone-r324-portable.ts"],
  ["ifc-standalone-owned-earlier-ceilings","ifc-standalone-r325-portable.ts"],
  ["ifc-standalone-earlier-material-precision-and-sharp-i","ifc-standalone-r326-portable.ts"],
  ["ifc-standalone-offline-retained-integrity","ifc-standalone-r327-portable.ts"],
  ["ifc-standalone-rings-language-and-occurrence-material","ifc-standalone-r328-combined.ts"],
  ["ifc-standalone-online-entry-recovery","ifc-standalone-r329-portable.ts"],
  ["ifc-standalone-targeted-previews-and-consistent-shell","ifc-standalone-r330-portable.ts"],
  ["ifc-standalone-bounded-shell-navigation","ifc-standalone-r331-portable.ts"],
  ["ifc-standalone-revision-preview-and-bounded-navigation","ifc-standalone-r331-combined-portable.ts"],
  ["ifc-standalone-earlier-material-and-origin-recovery","ifc-standalone-r332-portable.ts"],
  ["ifc-standalone-composite-material-source","ifc-standalone-r333-portable.ts"],
  ["ifc-standalone-column-depth-and-worker-envelopes","ifc-standalone-r334-portable.ts"],
  ["ifc-standalone-native-depth-units-and-response-recovery","ifc-standalone-r335-portable.ts"],
  ["ifc-standalone-depth-draft-and-inspection","ifc-standalone-r336-portable.ts"],
  ["ifc-standalone-depth-cancellation-retry","ifc-standalone-r337-portable.ts"],
  ["ifc-standalone-ifc2x3-wall-extrusion-depth","ifc-standalone-r338-portable.ts"],
  ["ifc-standalone-ifc4-wall-quantity-depth","ifc-standalone-r339-portable.ts"],
  ["ifc-standalone-wall-millimetres-advanced-side-wire","ifc-standalone-r342-portable.ts"],
  ["ifc-standalone-wall-quantity-set-and-advanced-wire","ifc-standalone-r343-portable.ts"],
  ["ifc-standalone-fast-large-wall-and-accessible-wire","ifc-standalone-r346-portable.ts"],
  ["ifc-standalone-bounded-point-wall-and-accessible-wire","ifc-standalone-r347-portable.ts"],
  ["ifc-standalone-imperial-column-depth","ifc-standalone-r348-portable.ts"],
  ["ifc-standalone-imperial-wall-depth","ifc-standalone-r352-portable.ts"],
  ["ifc-standalone-keyboard-vertex-measurement","ifc-standalone-r358-portable.ts"],
  ["ifc-standalone-measurement-shortcut-availability","ifc-standalone-r359-portable.ts"],
  ["ifc-standalone-native-depth-isolation-guidance","ifc-standalone-r360-portable.ts"],
  ["ifc-standalone-native-depth-hidden-guidance","ifc-standalone-r361-portable.ts"],
  ["ifc-standalone-authored-cap-and-focused-drop","ifc-standalone-r366-portable.ts"],
  ["ifc-standalone-earlier-open-and-source-owned-texture","ifc-standalone-r369-portable.ts"],
  ["ifc-standalone-signed-texture-repeat","ifc-standalone-r370-portable.ts"],
]);
const earlyPropertyScopes = new Set([
  "earlier-property-read-only",
  "earlier-property-private-label",
  "earlier-property-private-scalar",
  "earlier-property-private-text",
]);
const ownerModule = releaseModules.get(receipt.scope);
assert.ok(ownerModule !== undefined ? moduleName === ownerModule : earlyPropertyScopes.has(receipt.scope) &&
  /^ifc-earlier-(?:property-[a-z0-9-]+|(?:scalar|text)-portable)\.ts$/u.test(moduleName ?? ""));
const module = await import(pathToFileURL(join(import.meta.dirname, moduleName!)).href);
const plan = module.plan as { file: string; before: string | null; after: string | null; bytes: number }[];
const updates = module.updates as ReadonlyMap<string, string>;
const removals = module.removals as ReadonlyMap<string, string> | undefined;
assert.deepEqual(receipt.files, plan);
assert.equal(updates.size + (removals?.size ?? 0), plan.length);
assert.equal(new Set(plan.map(entry=>entry.file)).size,plan.length);

const root = process.cwd();
const artifact = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/";
function verifyPath(path: string) {
  const local = relative(root, path);
  assert.ok(!isAbsolute(local) && !local.startsWith(".." + sep));
  let part = root;
  for (const name of local.split(sep)) {
    part = join(part, name);
    assert.ok(!lstatSync(part, { throwIfNoEntry: false })?.isSymbolicLink(), "Symbolic link in source path");
  }
}

const items = plan.map(entry => {
  const ownedPart21=receipt.scope==="ifc-standalone-owned-earlier-ceilings"&&entry.file==="✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/🟦️.ts";
  assert.ok(entry.file.startsWith(artifact)||ownedPart21);
  const path = resolve(root, entry.file);
  assert.ok(path.length <= 256, "Source path exceeds the portability limit");
  verifyPath(path);
  const old = lstatSync(path, { throwIfNoEntry: false });
  assert.ok(!old || old.isFile());
  const before = old ? readFileSync(path) : undefined;
  assert.equal(before ? digest(before) : null, entry.before);
  if (entry.after === null) {
    const retired = new Map<string, readonly string[]>([
      ["ifc-standalone-ifc4-exact-ratio", ["🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/count-source.ts"]],
      ["ifc-standalone-ifc4-signed-area", ["🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/length-unit.ts", "🔎️details/✏️edit/signed_length.ts"]],
      ["ifc-standalone-authored-cap-and-focused-drop", ["🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-axis-aligned-advanced-cap.ts", "🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-straight-advanced-boundary.ts"]],
    ]);
    assert.ok(retired.get(receipt.scope)?.some(file=>entry.file===artifact+file));
    assert.ok(before && entry.before && !updates.has(path));
    assert.equal(removals?.get(path), entry.before);
    assert.equal(entry.bytes, 0);
    return { path, old, before, after: undefined, entry };
  }
  const source = updates.get(path);
  assert.ok(source !== undefined);
  const after = Buffer.from(source);
  assert.equal(digest(after), entry.after);
  assert.equal(after.length, entry.bytes);
  return { path, old, before, after, entry };
});

const verification = ({ path, entry }: (typeof items)[number]) => {
  verifyPath(path);
  const stat = lstatSync(path, { throwIfNoEntry: false });
  assert.ok(!stat || stat.isFile());
  assert.equal(stat ? digest(readFileSync(path)) : null, entry.before);
};

if (mode === "--apply") {
  const staged = mkdtempSync(join(directory, "property-install-"));
  const installed: number[] = [];
  try {
    const pending = [...items.entries()].filter(([,item])=>item.entry.before!==item.entry.after);
    for (const [index, item] of pending) {
      if (item.after) writeFileSync(join(staged, index + "-next"), item.after, { flag: "wx" });
      if (item.before) {
        writeFileSync(join(staged, index + "-prior"), item.before, { flag: "wx" });
        if (item.after) chmodSync(join(staged, index + "-next"), item.old!.mode & 0o777);
        chmodSync(join(staged, index + "-prior"), item.old!.mode & 0o777);
      }
    }
    for (const item of items) verification(item);
    const dependencyOrder = (item: (typeof items)[number]) => !item.after ? 2 : item.before ? 1 : 0;
    const installOrder = pending.sort(([,a],[,b])=>dependencyOrder(a)-dependencyOrder(b));
    for (const [index, item] of installOrder) {
      verification(item);
      if (!item.after) {
        unlinkSync(item.path);
        installed.push(index);
        continue;
      }
      const source = join(staged, index + "-next");
      if (item.before) renameSync(source, item.path);
      else {
        mkdirSync(dirname(item.path), { recursive: true });
        verifyPath(item.path);
        linkSync(source, item.path);
      }
      installed.push(index);
    }
    for (const item of items) {
      const current=lstatSync(item.path,{throwIfNoEntry:false});
      assert.ok(!current || current.isFile());
      assert.equal(current ? digest(readFileSync(item.path)) : null,item.entry.after);
    }
  } catch (failure) {
    for (const index of installed.reverse()) {
      const item = items[index]!;
      const current=lstatSync(item.path,{throwIfNoEntry:false});
      if (!item.after) {
        if (!current) {
          verifyPath(item.path);
          try { linkSync(join(staged,index+"-prior"),item.path); }
          catch (error) { if ((error as NodeJS.ErrnoException).code!=="EEXIST") throw error; }
        }
        continue;
      }
      if (!current?.isFile() || digest(readFileSync(item.path)) !== item.entry.after) continue;
      if (item.before) renameSync(join(staged, index + "-prior"), item.path);
      else unlinkSync(item.path);
    }
    throw failure;
  } finally {
    rmSync(staged, { recursive: true, force: true });
  }
}
console.log(JSON.stringify({ plan: expectedPin, installed: mode === "--apply", count: items.length }));
