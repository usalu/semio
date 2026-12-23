import type { OpenedArtifactV1, OpenedCheckV1, OpenedUiV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";
import scenarios from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { REMODEL_FINALIZATION_WAIT_MS, REMODEL_RECONSTRUCTION_WAIT_MS, REMODEL_RUN_STATE_V1, waitRemodelRunV1 } from "./⏱️wait/🟦️.ts";
import pickerCases from "../../../🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📚️examples/🧪️tests/🧫️picker/🔣️.json" with { type: "json" };
import windowCases from "../🧫️fixtures/🪟️windows.json" with { type: "json" };
import { archiveBytesEqualV1, archiveWitnessV1, coldArchiveStatusV1, snapshotWitnessV1, snapshotUndoRedoObservedV1, corruptImportObservedV1, abortObservedV1, finalizationObservedV1, mediaImportObservedV1, meshDownloadWitnessV1, qcDownloadWitnessV1, remodelBoundEditorV1, remodelInputsV1, undoRedoObservedV1, independentControlsV1, windowsViewerStatusV1 } from "../📋️report/🟦️.ts";

const editor = "s.remodel.remodeling@1/*#editor";
const surfaceSelector = '[data-surface-app-id][data-surface-window-id]';
const attributes = ["data-surface-app-id", "data-surface-role", "data-surface-session-instance-id", "data-surface-window-id", "data-surface-window-kind-id", "data-surface-space-id", "data-surface-document-id"] as const;

/** 🎛️ The footer Command panel row of a command: a command row is addressed `command.<owner key>.<verb>` and lives in its category tab, never in a window's Actions pane. */
const commandRowV1 = (verb: string) => '[id^="command."][id$=".' + verb + '"]:not([id^="command.category."])';
const commandCategoryTabsV1 = '[id^="command.category."]:not([id$=".form"]):not([id$=".list"])';
const hexEscapeV1 = (value: string) => [...value].map(character => "\\" + character.codePointAt(0)!.toString(16) + " ").join("");
const commandVisibleV1 = async (ui: OpenedUiV1, selector: string) => (await ui.observe(selector, [], false)).some(item => item.visible);

/** 📑️ Shows one panel tab. Pressing an open tab folds it, so an already selected tab is never pressed again. */
export async function openTabV1(ui: OpenedUiV1, selector: string): Promise<boolean> {
  const tab = (await ui.observe(selector, ["aria-selected", "aria-pressed"], false)).find(item => item.visible);
  if (!tab) return false;
  if (tab.attributes["aria-selected"] !== "true" && tab.attributes["aria-pressed"] !== "true") await ui.click(selector);
  return true;
}

const panelTabV1 = (id: string) => '[data-slot="panel-tab-button"][id="' + id + '"]';

/** 🎛️ Opens the footer Command panel and walks its category tabs until the row of `verb` is present; answers its selector, or `null` when the command is not offered. */
async function reachCommandV1(ui: OpenedUiV1, verb: string): Promise<string | null> {
  const row = commandRowV1(verb);
  if (await commandVisibleV1(ui, row)) return row;
  if (!(await commandVisibleV1(ui, commandCategoryTabsV1))) await ui.click('[id="framework.category.command"]');
  await new Promise(resolve => setTimeout(resolve, 400));
  for (const tab of await ui.observe(commandCategoryTabsV1, ["id"], false)) {
    if (await commandVisibleV1(ui, row)) break;
    if (tab.attributes.id) { await ui.click('[id="' + hexEscapeV1(tab.attributes.id) + '"]'); await new Promise(resolve => setTimeout(resolve, 300)); }
  }
  return (await commandVisibleV1(ui, row)) ? row : null;
}

const hexSelectorV1 = (name: string, value: string) => '[' + name + '="' + hexEscapeV1(value) + '"]';
const delayV1 = () => new Promise(resolve => setTimeout(resolve, 500));

/** 🧱️ Whether one bound window body renders text or a painted canvas, over every node it holds. */
async function renderedBodyV1(ui: OpenedUiV1, scope: string) {
  const nodes = await ui.census(scope + ' [data-ui-node-key]:not([aria-busy="true"]):not([data-unknown-component])', "data-ui-node-key");
  const canvasSelector = scope + " canvas:visible";
  const canvas = nodes.rendered === 0 && (await ui.observe(canvasSelector, [], false)).length === 1 ? await ui.canvas(canvasSelector) : null;
  return { nodes, renderedText: nodes.rendered > 0, canvas, populated: nodes.rendered > 0 || !!(canvas && canvas.visiblePixels > 0 && canvas.colors > 1) };
}

/** 🪟 What one mode's pair of duplicate windows published; the selectors stay valid across a reload. */
export type RemodelWindowWitnessV1 = Readonly<{ mode: string; independent: boolean | null; roots: readonly string[]; controls: readonly string[]; values: readonly (string | null)[]; evidence: string }>;

const publishedV1 = async (ui: OpenedUiV1, controls: readonly string[]) => (await Promise.all(controls.map(control => ui.observe(control, ["data-published-value"], false)))).map(rows => rows.length === 1 && rows[0]!.visible ? rows[0]!.attributes["data-published-value"] ?? null : null);

const unfoldMeasuresV1 = async (ui: OpenedUiV1, roots: readonly string[]) => {
  for (const root of roots) {
    const toggle = root + ' [id$=".measures.unfold"]';
    if ((await ui.observe(toggle, [], false)).some(row => row.visible)) await ui.click(toggle);
  }
};

/** 🪟 Exercises real duplicate windows and records their independently published controls. */
export async function inspectRemodelWindowsV1(context: OpenedArtifactV1): Promise<readonly RemodelWindowWitnessV1[]> {
  const witnesses: RemodelWindowWitnessV1[] = [], ui = context.a;
  for (const item of windowCases) {
    const unknown = (evidence: string) => witnesses.push({ mode: item.mode, independent: null, roots: [], controls: [], values: [], evidence: item.mode + ": " + evidence });
    try {
      context.signal.throwIfAborted();
      console.log("[remodel] Inspecting " + item.mode + " window instances");
      const nav = '[id="playground.navbar.modes.' + item.mode + '"]';
      if (!(await ui.observe(nav, [], false)).some(row => row.visible)) { unknown("mode unavailable"); continue; }
      await ui.press(nav, "Enter");
      const body = hexSelectorV1("data-surface-app-id", editor) + '[data-surface-role="editor"]' + hexSelectorV1("data-surface-space-id", context.spaceId) + hexSelectorV1("data-surface-document-id", context.documentId) + hexSelectorV1("data-surface-window-kind-id", item.kind);
      const active = '[data-slot="window"][data-active="true"] ' + body;
      const deadline = Date.now() + 15_000;
      let selected = await ui.observe(active, attributes, false);
      while (!selected.some(row => row.visible) && Date.now() < deadline) { context.signal.throwIfAborted(); await delayV1(); selected = await ui.observe(active, attributes, false); }
      const original = selected.find(row => row.visible)?.attributes["data-surface-window-id"];
      if (!original) { unknown("scoped active window unavailable"); continue; }
      const prior = (await ui.observe(body, attributes, false)).map(row => row.attributes["data-surface-window-id"]);
      await ui.press(nav, "ControlOrMeta+Shift+N");
      let duplicates = await ui.observe(body, attributes, false), added: string | null = null;
      const duplicateDeadline = Date.now() + 15_000;
      while (Date.now() < duplicateDeadline) {
        context.signal.throwIfAborted();
        added = duplicates.find(row => row.visible && row.attributes["data-surface-window-id"] && !prior.includes(row.attributes["data-surface-window-id"]))?.attributes["data-surface-window-id"] ?? null;
        if (added) break;
        await delayV1(); duplicates = await ui.observe(body, attributes, false);
      }
      if (!added) { unknown(JSON.stringify({ original, duplicates, result: "duplicate unavailable" })); continue; }
      const roots = [original, added].map(id => '[data-slot="window"]:has(' + body + hexSelectorV1("data-surface-window-id", id) + ')');
      await unfoldMeasuresV1(ui, roots);
      const controls = [original, added].map((id, index) => roots[index] + " " + hexSelectorV1("id", id + "/" + item.measure));
      const before = await publishedV1(ui, controls);
      let after = before;
      if (!before.includes(null)) {
        if (item.control === "toggle") await ui.press(controls[0]!, "Space");
        else if (item.control === "slider") {
          const thumb = controls[0]! + ' [role="slider"]', current = await ui.observe(thumb, ["aria-valuenow", "aria-valuemax", "aria-disabled"], false);
          if (current[0]?.attributes["aria-disabled"] !== "true" && Number(current[0]?.attributes["aria-valuemax"] ?? 0) > 0) await ui.press(thumb, Number(current[0]?.attributes["aria-valuenow"] ?? 0) >= Number(current[0]?.attributes["aria-valuemax"] ?? 0) ? "ArrowLeft" : "ArrowRight");
        } else {
          await ui.click(controls[0]!);
          const cameras = before[0] === "gcps";
          const option = cameras ? (context.locale === "de" ? "Kameras" : "Cameras") : (context.locale === "de" ? "Passpunkte" : "Ground control points");
          const choice = '[role="option"]:text-is("' + option + '")';
          if ((await ui.observe(choice, [], false)).some(row => row.visible)) await ui.click(choice);
          else await ui.press(controls[0]!, "Escape");
        }
        const changedDeadline = Date.now() + 15_000;
        do { context.signal.throwIfAborted(); await delayV1(); after = await publishedV1(ui, controls); } while (JSON.stringify(before) === JSON.stringify(after) && Date.now() < changedDeadline);
      }
      const independent = independentControlsV1(before, after);
      witnesses.push({ mode: item.mode, independent, roots, controls, values: after, evidence: JSON.stringify({ mode: item.mode, kind: item.kind, original, added, before, after, independent }) });
    } catch (error) { context.signal.throwIfAborted(); unknown(String(error).slice(0, 500)); }
  }
  return witnesses;
}

/** 🔄️ Reloads A once and reads every independently configured control pair back from the same window ids. */
async function persistedWindowsV1(context: OpenedArtifactV1, windows: readonly RemodelWindowWitnessV1[], evidence: string[]): Promise<ReadonlyMap<string, boolean>> {
  const persisted = new Map<string, boolean>(), ui = context.a, configured = windows.filter(row => row.independent === true);
  if (configured.length === 0) return persisted;
  if (!context.reload) { evidence.push("The harness offers no reload."); return persisted; }
  try { await context.reload("a"); }
  catch (error) { context.signal.throwIfAborted(); evidence.push("Reload of A failed: " + String(error).slice(0, 500)); return persisted; }
  for (const row of configured) {
    try {
      const nav = '[id="playground.navbar.modes.' + row.mode + '"]';
      await ui.press(nav, "Enter");
      const deadline = Date.now() + 30_000;
      let values: readonly (string | null)[] = [];
      do {
        context.signal.throwIfAborted();
        await delayV1();
        await unfoldMeasuresV1(ui, row.roots);
        values = await publishedV1(ui, row.controls);
      } while (JSON.stringify(values) !== JSON.stringify(row.values) && Date.now() < deadline);
      persisted.set(row.mode, JSON.stringify(values) === JSON.stringify(row.values));
      evidence.push(JSON.stringify({ mode: row.mode, beforeReload: row.values, afterReload: values }));
    } catch (error) { context.signal.throwIfAborted(); evidence.push("Reloaded " + row.mode + " windows were not observable: " + String(error).slice(0, 500)); }
  }
  return persisted;
}

/** 🖼️ Shows the Model window in every editor among `editors`, waits for its canvas and pictures both people. */
async function pictureModelV1(context: OpenedArtifactV1, name: string, editors: readonly OpenedUiV1[]): Promise<void> {
  if (!context.capture) return;
  for (const ui of editors) await ui.press('[id="playground.navbar.modes.model"]', "Enter");
  for (const ui of [context.a, context.b]) for (const deadline = Date.now() + 15_000; !(await commandVisibleV1(ui, '[data-slot="window"] canvas:visible')) && Date.now() < deadline;) { context.signal.throwIfAborted(); await delayV1(); }
  await new Promise(resolve => setTimeout(resolve, 3_000));
  await context.capture(name);
}

const editingCommandsV1 = ["importFrames", "importVideo", "addStream", "addGcp", "calibrateCameras"];
const editingControlsV1 = [panelTabV1("remodeling.run"), panelTabV1("remodeling.media"), '[data-ui-node-key^="framework.toolRun."]', '[id="action.undo"]:not([disabled]):not([aria-disabled="true"])', '[id="action.redo"]:not([disabled]):not([aria-disabled="true"])'];
const editingKeysV1 = ["ControlOrMeta+Enter", "ControlOrMeta+Shift+Enter", "ControlOrMeta+Alt+Enter", "ControlOrMeta+z", "Delete"];

/** 🔒️ Whether the viewer offers no import, run, finalize or undo and its edit keys leave the shared document as `original` on both sides. */
async function viewerReadOnlyV1(context: OpenedArtifactV1, surface: string, original: Uint8Array, exports: readonly [string, string], evidence: string[]): Promise<boolean> {
  const offered: string[] = [];
  for (const verb of editingCommandsV1) if ((await reachCommandV1(context.b, verb)) !== null) offered.push(verb);
  for (const control of editingControlsV1) if (await commandVisibleV1(context.b, control)) offered.push(control);
  for (const key of editingKeysV1) await context.b.press(surface, key);
  await new Promise(resolve => setTimeout(resolve, 5_000));
  const actions = [await reachCommandV1(context.a, "exportArtifactDocument") ?? exports[0], await reachCommandV1(context.b, "exportArtifactDocument") ?? exports[1]] as const;
  const [editorFile, viewerFile] = await Promise.all([context.a.download(actions[0]), context.b.download(actions[1])]);
  const unchanged = [editorFile, viewerFile].map(file => archiveBytesEqualV1(original, archiveWitnessV1(file.name, file.bytes, file.mime).raw));
  evidence.push(JSON.stringify({ offered, attempted: editingKeysV1, unchangedInEditor: unchanged[0], unchangedInViewer: unchanged[1] }));
  return offered.length === 0 && unchanged.every(Boolean);
}

/** 👁️ Checks independent windows, the viewer of the same artifact, equal exports, a viewer that cannot edit and window configuration across a reload of A. */
export async function inspectRemodelViewerV1(context: OpenedArtifactV1, windows: readonly RemodelWindowWitnessV1[]): Promise<readonly OpenedCheckV1[]> {
  const evidence = windows.map(row => row.evidence);
  let bound: boolean | null = null, rendered: boolean | null = null, archivesEqual: boolean | null = null, readOnly: boolean | null = null, persisted: ReadonlyMap<string, boolean> = new Map();
  try {
    const [a, b] = await Promise.all([context.a.observe(surfaceSelector, attributes, false), context.b.observe(surfaceSelector, attributes, false)]);
    const matches = (item: typeof a[number], role: string) => item.visible && item.attributes["data-surface-app-id"] === `s.remodel.remodeling@1/*#${role}` && item.attributes["data-surface-role"] === role && item.attributes["data-surface-space-id"] === context.spaceId && item.attributes["data-surface-document-id"] === context.documentId && ["data-surface-session-instance-id", "data-surface-window-id", "data-surface-window-kind-id"].every(key => !!item.attributes[key]?.trim());
    const viewers = b.filter(item => matches(item, "viewer"));
    bound = a.some(item => matches(item, "editor")) && viewers.length > 0;
    evidence.push(JSON.stringify({ phase: "viewer", actor: "B", spaceId: context.spaceId, documentId: context.documentId, bound, a, b }));
    if (bound) {
      const bodies = await Promise.all(viewers.map(item => renderedBodyV1(context.b, attributes.map(key => hexSelectorV1(key, item.attributes[key] ?? "")).join(""))));
      rendered = bodies.some(body => body.populated);
      evidence.push(JSON.stringify({ rendered, bodies }));
      await pictureModelV1(context, "viewer", [context.a]);
      const [editorAction, viewerAction] = [await reachCommandV1(context.a, "exportArtifactDocument"), await reachCommandV1(context.b, "exportArtifactDocument")];
      if (editorAction !== null && viewerAction !== null) {
        const [left, right] = await Promise.all([context.a.download(editorAction), context.b.download(viewerAction)]);
        const original = archiveWitnessV1(left.name, left.bytes, left.mime), viewed = archiveWitnessV1(right.name, right.bytes, right.mime);
        archivesEqual = archiveBytesEqualV1(original.raw, viewed.raw);
        evidence.push(JSON.stringify({ original: { sha256: original.sha256, bytes: original.bytes, members: original.members }, viewed: { sha256: viewed.sha256, bytes: viewed.bytes, members: viewed.members }, archivesEqual }));
        readOnly = await viewerReadOnlyV1(context, attributes.map(key => hexSelectorV1(key, viewers[0]!.attributes[key] ?? "")).join(""), original.raw, [editorAction, viewerAction], evidence);
      } else evidence.push("Document export was not visible on both surfaces.");
      persisted = await persistedWindowsV1(context, windows, evidence);
    }
  } catch (error) { context.signal.throwIfAborted(); evidence.push("Viewer observation unavailable: " + String(error).slice(0, 500)); }
  const observed = { windows: windows.map(row => ({ mode: row.mode, independent: row.independent, persisted: persisted.get(row.mode) ?? null })), bound, rendered, archivesEqual, readOnly };
  const status = windowsViewerStatusV1(windowCases.map(row => row.mode), observed);
  return [{ id: "windows-and-viewer", status, evidence: [...evidence, JSON.stringify(observed)] }];
}

/** ❄️ Compares the real exported document from the original and freshly opened profiles. */
export async function inspectRemodelColdV1(context: OpenedArtifactV1): Promise<readonly OpenedCheckV1[]> {
  const id = "cold-reopen", escape = (value: string) => [...value].map(character => "\\" + character.codePointAt(0)!.toString(16) + " ").join("");
  try {
    const [a, b] = await Promise.all([context.a.observe(surfaceSelector, attributes, false), context.b.observe(surfaceSelector, attributes, false)]);
    const owns = (item: typeof a[number]) => item.visible && item.attributes["data-surface-app-id"] === editor && item.attributes["data-surface-role"] === "editor" && item.attributes["data-surface-space-id"] === context.spaceId && item.attributes["data-surface-document-id"] === context.documentId && !!item.attributes["data-surface-session-instance-id"]?.trim() && !!item.attributes["data-surface-window-id"]?.trim();
    if (!a.some(owns) || !b.some(owns)) return [{ id, status: "unexecuted", evidence: ["The original and fresh editor bodies were not both bound to the actual artifact."] }];
    const window = '[data-slot="window"][data-active="true"]:has([data-surface-app-id="' + escape(editor) + '"][data-surface-space-id="' + escape(context.spaceId) + '"][data-surface-document-id="' + escape(context.documentId) + '"])';
    const [aAction, bAction] = [await reachCommandV1(context.a, "exportArtifactDocument"), await reachCommandV1(context.b, "exportArtifactDocument")];
    if (aAction === null || bAction === null) return [{ id, status: "unexecuted", evidence: ["The document export command was not offered in both profiles."] }];
    const [left, right] = await Promise.all([context.a.download(aAction), context.b.download(bAction)]);
    const original = archiveWitnessV1(left.name, left.bytes, left.mime), reopened = archiveWitnessV1(right.name, right.bytes, right.mime);
    const same = archiveBytesEqualV1(original.raw, reopened.raw);
    await pictureModelV1(context, "cold-reopened", [context.a, context.b]);
    return [{ id, status: coldArchiveStatusV1(original.raw, reopened.raw, original.members), evidence: [JSON.stringify({ spaceId: context.spaceId, documentId: context.documentId, a, b, original: { sha256: original.sha256, bytes: original.bytes, members: original.members }, reopened: { sha256: reopened.sha256, bytes: reopened.bytes, members: reopened.members }, same })] }];
  } catch (error) {
    context.signal.throwIfAborted();
    return [{ id, status: "unexecuted", evidence: [String(error).slice(0, 500)] }];
  }
}

/** 🔢️ The stream rows of the Media panel as `[streams, photos and frames]`, read from each row's own title. */
const mediaCountsV1 = (items: readonly { readonly visible: boolean; readonly text: string }[]): number[] => {
  const rows = items.filter(item => item.visible);
  return [rows.length, rows.reduce((total, item) => total + Number(item.text.match(/(\d+) (?:photos?|Fotos?|frames?)/iu)?.[1] ?? 0), 0)];
};

/** 🪟 Verifies both visible editor bodies belong to the actual shared document. */
export async function inspectRemodelOpenedV1(context: OpenedArtifactV1, repoRoot: string): Promise<readonly OpenedCheckV1[]> {
  const rows: { id: string; status: "unexecuted" | "passed" | "failed" | "unsupported"; evidence: string[] }[] = scenarios.map(row => ({ id: row.id, status: "unexecuted", evidence: [] }));
  const row = (id: string) => rows.find(item => item.id === id)!;
  const halted = (id: string) => row(id).status !== "passed";
  let stage = "identity";
  const escape = (value: string) => [...value].map(character => "\\" + character.codePointAt(0)!.toString(16) + " ").join("");
  try {
  const identify = async (ui: OpenedUiV1) => {
    const surfaces = (await ui.observe(surfaceSelector, attributes, false)).filter(item => item.visible && item.attributes["data-surface-app-id"] === editor && item.attributes["data-surface-role"] === "editor");
    return Promise.all(surfaces.map(async item => {
      const value = (key: typeof attributes[number]) => item.attributes[key] ?? null;
      const app = value("data-surface-app-id"), role = value("data-surface-role"), instance = value("data-surface-session-instance-id"), window = value("data-surface-window-id"), kind = value("data-surface-window-kind-id"), space = value("data-surface-space-id"), document = value("data-surface-document-id");
      const scope = (instance && window && space === context.spaceId && document === context.documentId)
        ? attributes.map(key => '[' + key + '="' + escape(value(key) ?? "") + '"]').join("") : null;
      const body = scope === null ? null : await renderedBodyV1(ui, scope);
      return { app, role, instance, window, kind, space, document, visible: item.visible, populated: body?.populated ?? false, renderedText: body?.renderedText ?? false, canvas: body?.canvas ?? null, nodes: body?.nodes ?? null };
    }));
  };
  const same = (left: unknown, right: unknown) => JSON.stringify(left) === JSON.stringify(right);
  const settled = async <T>(read: () => Promise<T>, done: (value: T) => boolean): Promise<T> => {
    const deadline = Date.now() + 30_000;
    let value = await read();
    while (!done(value) && Date.now() < deadline) {
      context.signal.throwIfAborted();
      await new Promise(resolve => setTimeout(resolve, 500));
      value = await read();
    }
    return value;
  };
  context.signal.throwIfAborted();
  const [a, b] = await Promise.all([identify(context.a), identify(context.b)]);
  const matches = (side: typeof a) => side.every(item => item.space === context.spaceId && item.document === context.documentId) && remodelBoundEditorV1(side);
  row("identity").evidence.push(JSON.stringify({ spaceId: context.spaceId, documentId: context.documentId, a, b }));
  if (!matches(a) || !matches(b)) { row("identity").status = "failed"; return rows; }
  row("identity").status = "passed";
  stage = "locales-and-modes";
  const modes = row(stage), language = '[id="framework.settings.language"][role="combobox"]';
  let localeModesPassed = true;
  for (const locale of ["en", "de", context.locale]) {
    context.signal.throwIfAborted();
    if (!(await openTabV1(context.a, panelTabV1("framework.settings")))) { modes.status = "unsupported"; localeModesPassed = false; break; }
    await openTabV1(context.a, panelTabV1("framework.settings.general"));
    if (!(await context.a.observe(language, [], false)).some(item => item.visible)) { modes.status = "unsupported"; localeModesPassed = false; break; }
    await context.a.click(language);
    const option = '[role="option"][data-value="' + locale + '"]';
    if (!(await context.a.observe(option, [], false)).some(item => item.visible)) { modes.status = "unsupported"; localeModesPassed = false; break; }
    await context.a.click(option);
    const actual = await context.a.observe("html", ["lang"], false);
    await context.a.press(language, "Escape");
    const observedLocale = actual[0]?.attributes.lang ?? "";
    let layoutPass = new RegExp("^" + locale + "(?:-|$)", "iu").test(observedLocale);
    for (const [id, kind] of [["capture", "remodeling-frames"], ["model", "remodeling-main"], ["analyze", "remodeling-report"]] as const) {
      const selector = '[id="playground.navbar.modes.' + id + '"]';
      if (!(await context.a.observe(selector, [], false)).some(item => item.visible)) { layoutPass = false; break; }
      await context.a.press(selector, "Enter");
      const deadline = Date.now() + 15_000;
      let button = await context.a.observe(selector, ["aria-pressed"], false);
      const windowAttributes = ["data-surface-window-kind-id", "data-surface-app-id", "data-surface-role", "data-surface-space-id", "data-surface-document-id"];
      const windowOk = (item: Awaited<ReturnType<OpenedUiV1["observe"]>>[number]) => item.visible && item.attributes["data-surface-window-kind-id"] === kind && item.attributes["data-surface-app-id"] === editor && item.attributes["data-surface-role"] === "editor" && item.attributes["data-surface-space-id"] === context.spaceId && item.attributes["data-surface-document-id"] === context.documentId;
      let windows = await context.a.observe(surfaceSelector, windowAttributes, false);
      while ((!button.some(item => item.visible && item.attributes["aria-pressed"] === "true") || !windows.some(windowOk)) && Date.now() < deadline) {
        context.signal.throwIfAborted();
        await new Promise(resolve => setTimeout(resolve, 500));
        button = await context.a.observe(selector, ["aria-pressed"], false);
        windows = await context.a.observe(surfaceSelector, windowAttributes, false);
      }
      const passed = button.some(item => item.visible && item.attributes["aria-pressed"] === "true") && windows.some(windowOk);
      modes.evidence.push(JSON.stringify({ locale, observedLocale, mode: id, kind, button, windows }));
      layoutPass &&= passed;
    }
    localeModesPassed &&= layoutPass;
  }
  if (localeModesPassed) modes.status = "passed";
  if (halted(stage)) return rows;
  stage = "examples";
  const examples = row(stage), observedExamples = new Set<string>();
  for (const { id, expected } of pickerCases.examples) {
    context.signal.throwIfAborted();
    const picker = '[id="playground.navbar.fixture"][role="combobox"]';
    if (!(await context.a.observe(picker, [])).some(item => item.visible)) { examples.status = "unsupported"; break; }
    await context.a.click(picker);
    const option = '[role="option"][data-value="' + id + '"]';
    const observed = await context.a.observe(option, []);
    if (!observed.some(item => item.visible)) { examples.status = "unsupported"; break; }
    await context.a.click(option);
    const media = panelTabV1("remodeling.media"), calibration = panelTabV1("remodeling.calibration");
    let streamRows: Awaited<ReturnType<OpenedUiV1["observe"]>> = [], cameraRows: Awaited<ReturnType<OpenedUiV1["observe"]>> = [];
    const streamPrefix = "remodeling-media.stream.", cameraPrefix = "remodeling-calibration.camera.";
    const matchesIds = (rows: typeof streamRows, prefix: string, ids: readonly string[]) => {
      const keys = rows.filter(item => item.visible).map(item => item.attributes["data-ui-node-key"]);
      return keys.length === ids.length && ids.every(key => keys.includes(prefix + key));
    };
    const mediaMatches = () => {
      const [streams, frames] = mediaCountsV1(streamRows);
      return streams === expected.streamIds.length && frames === expected.frames && matchesIds(streamRows, streamPrefix, expected.streamIds);
    };
    if (await openTabV1(context.a, media)) {
      const deadline = Date.now() + 30_000;
      do {
        context.signal.throwIfAborted();
        streamRows = await context.a.observe('[data-ui-node-key^="' + streamPrefix + '"]', ["data-ui-node-key"]);
        if (mediaMatches()) break;
        await new Promise(resolve => setTimeout(resolve, 500));
      } while (Date.now() < deadline);
    }
    const calibrationVisible = await openTabV1(context.a, calibration);
    if (calibrationVisible) cameraRows = await settled(() => context.a.observe('[data-ui-node-key^="' + cameraPrefix + '"]', ["data-ui-node-key"]), rows => matchesIds(rows, cameraPrefix, expected.cameraIds));
    const matched = mediaMatches() && calibrationVisible && matchesIds(cameraRows, cameraPrefix, expected.cameraIds);
    if (matched) observedExamples.add(id);
    examples.evidence.push(JSON.stringify({ selected: id, option: observed, expected, streamRows, cameraRows, matched }));
  }
  if (observedExamples.size === pickerCases.examples.length) examples.status = "passed";
  if (halted(stage)) return rows;
  const activeWindow = '[data-slot="window"][data-active="true"]:has([data-surface-app-id="' + escape(editor) + '"][data-surface-space-id="' + escape(context.spaceId) + '"][data-surface-document-id="' + escape(context.documentId) + '"])';
  stage = "import-images";
  const unfold = async (ui: OpenedUiV1) => {
    const toggles = await ui.observe(activeWindow + ' [data-folded="true"] [id$=".engagement.toggle"]', ["id"], false);
    for (const toggle of toggles) if (toggle.visible && toggle.attributes.id) await ui.click(activeWindow + ' [id="' + escape(toggle.attributes.id) + '"]');
  };
  const archive = async (ui: OpenedUiV1) => {
    const action = await reachCommandV1(ui, "exportArtifactDocument");
    if (action === null) return null;
    const file = await ui.download(action);
    return archiveWitnessV1(file.name, file.bytes, file.mime);
  };
  const snapshot = async (ui: OpenedUiV1) => {
    const action = await reachCommandV1(ui, "exportSnapshotFile");
    if (action === null) return null;
    try { const file = await ui.download(action); return await snapshotWitnessV1(file.name, file.bytes, file.mime, context.signal); }
    catch (error) { context.signal.throwIfAborted(); row(stage).evidence.push("Snapshot download unavailable: " + String(error).slice(0, 500)); return null; }
  };
  await openTabV1(context.a, panelTabV1("remodeling.media"));
  await openTabV1(context.b, panelTabV1("remodeling.media"));
  const summary = (ui: OpenedUiV1) => ui.observe('[data-ui-node-key^="remodeling-media.stream."]', []);
  const streams = () => context.a.observe('[data-ui-node-key^="remodeling-media.stream."]', ["data-ui-node-key"]);
  const counts = mediaCountsV1;
  await unfold(context.a);
  const choose = async (id: string, actionId: string, assets: string) => {
    stage = id;
    const target = row(id), action = await reachCommandV1(context.a, actionId);
    if (action === null) { target.status = "unsupported"; return; }
    const before = await summary(context.a), beforeStreams = await streams();
    const inputs = remodelInputsV1(repoRoot, assets);
    const name = inputs[0]?.split(/[\\/]/u).at(-1) ?? "";
    const invalidImport = context.locale === "de" ? `„${name}“ kann nicht importiert werden: nicht unterstützte oder beschädigte Bild- oder Videodaten.` : `Cannot import ${name}: unsupported or corrupt image or video data.`;
    const checkArchive = id === "import-corrupt" || id === "import-jpeg";
    const archiveBefore = checkArchive ? await archive(context.a) : null;
    const alertsBefore = id === "import-corrupt" ? await context.a.observe('[role="alert"],[data-semio-transient-notice]', []) : [];
    try {
      await context.a.chooseFiles(action, inputs);
      const deadline = Date.now() + (id === "import-video" ? 120_000 : 60_000);
      const frames = id === "import-images" || id === "import-append" ? 3 : id === "import-video" ? 45 : id === "import-jpeg" ? 1 : 0;
      let progressAt = Date.now(), after = await summary(context.a), newAlert = "";
      while ((frames === 0 ? !newAlert : counts(before).length !== 2 || counts(after)[1] !== counts(before)[1]! + frames) && Date.now() < deadline) {
        context.signal.throwIfAborted();
        if (Date.now() - progressAt >= 10_000) { console.log("[remodel] Waiting for " + id); progressAt = Date.now(); }
        await new Promise(resolve => setTimeout(resolve, 500));
        after = await summary(context.a);
        if (id === "import-corrupt") {
          const alerts = await context.a.observe('[role="alert"],[data-semio-transient-notice]', []);
          newAlert = alerts.find(item => item.visible && name.length > 0 && item.text.includes(invalidImport) && !alertsBefore.some(old => old.text === item.text))?.text ?? "";
        }
      }
      const afterStreams = await streams();
      let peer = await summary(context.b);
      while (JSON.stringify(counts(peer)) !== JSON.stringify(counts(after)) && Date.now() < deadline) {
        context.signal.throwIfAborted();
        await new Promise(resolve => setTimeout(resolve, 500));
        peer = await summary(context.b);
      }
      const archiveAfter = checkArchive ? await archive(context.a) : null;
      const corruptUnchanged = archiveBefore !== null && archiveAfter !== null && archiveBytesEqualV1(archiveBefore.raw, archiveAfter.raw);
      target.evidence.push(JSON.stringify({ before, after, peer, beforeStreams, afterStreams, selection: assets, newAlert, corruptUnchanged, archiveBefore: archiveBefore?.sha256 ?? null, archiveAfter: archiveAfter?.sha256 ?? null }));
      if (id === "import-corrupt" && corruptImportObservedV1(newAlert, corruptUnchanged, counts(before), counts(after), counts(peer))) target.status = "passed";
      if (frames > 0) {
        const sharedCountsAndStream = mediaImportObservedV1(counts(before), counts(after), counts(peer), frames, beforeStreams.filter(item => item.visible).map(item => item.attributes["data-ui-node-key"] ?? ""), afterStreams.filter(item => item.visible).map(item => ({ id: item.attributes["data-ui-node-key"] ?? "", text: item.text })));
        const durableMemberAdded = archiveBefore !== null && archiveAfter !== null && archiveAfter.members > archiveBefore.members;
        target.evidence.push(JSON.stringify({ sharedCountsAndStream, durableMemberAdded, membersBefore: archiveBefore?.members ?? null, membersAfter: archiveAfter?.members ?? null }));
        if (sharedCountsAndStream && (id !== "import-jpeg" || durableMemberAdded)) target.status = "passed";
      }
    } catch (error) {
      context.signal.throwIfAborted();
      target.status = "failed";
      target.evidence.push(String(error).slice(0, 500));
    }
  };
  await choose("import-images", "importFrames", "import-images");
  if (halted(stage)) return rows;
  await choose("import-jpeg", "importFrames", "import-jpeg");
  if (halted(stage)) return rows;
  await choose("import-corrupt", "importFrames", "import-corrupt");
  if (halted(stage)) return rows;
  await choose("import-append", "importFrames", "import-images");
  if (halted(stage)) return rows;
  await choose("import-video", "importVideo", "import-video");
  if (halted(stage)) return rows;
  stage = "import-cancel";
  const cancellation = row(stage), cancelInput = context.a.cancelFilePicker ? await reachCommandV1(context.a, "importFrames") : null;
  if (context.a.cancelFilePicker && cancelInput !== null) {
    try {
      const [beforeA, beforeB] = await Promise.all([archive(context.a), archive(context.b)]);
      await context.a.cancelFilePicker(cancelInput);
      const [afterA, afterB] = await Promise.all([archive(context.a), archive(context.b)]);
      const unchanged = beforeA !== null && beforeB !== null && afterA !== null && afterB !== null && archiveBytesEqualV1(beforeA.raw, beforeB.raw) && archiveBytesEqualV1(beforeA.raw, afterA.raw) && archiveBytesEqualV1(beforeB.raw, afterB.raw);
      cancellation.evidence.push(JSON.stringify({ pickerCancelled: true, unchanged, before: [beforeA?.sha256 ?? null, beforeB?.sha256 ?? null], after: [afterA?.sha256 ?? null, afterB?.sha256 ?? null] }));
      if (unchanged) cancellation.status = "passed";
    } catch (error) {
      context.signal.throwIfAborted();
      cancellation.status = "failed";
      cancellation.evidence.push(String(error).slice(0, 500));
    }
  }
  if (halted(stage)) return rows;
  stage = "run-controls-and-abort";
  const run = row(stage);
  const runTab = panelTabV1("remodeling.run");
  if (!(await openTabV1(context.a, runTab))) run.status = "unsupported";
  else {
    const state = async () => {
      const groups = await context.a.observe('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]', ["data-ui-node-key"]);
      const newest = groups.filter(item => item.visible).at(-1);
      const id = newest?.attributes["data-ui-node-key"]?.match(/^framework\.toolRun\.(\d+)\.status$/u)?.[1];
      return newest && id ? [{ ...newest, text: newest.text + " run " + id }] : [];
    };
    const result = state;
    const waitState = async (pattern: RegExp, duration: number) => {
      const deadline = Date.now() + duration;
      let last = await state(), progressAt = Date.now();
      while (!last.some(item => pattern.test(item.text)) && Date.now() < deadline) {
        context.signal.throwIfAborted();
        if (Date.now() - progressAt >= 10_000) { console.log("[remodel] Waiting for reconstruction state"); progressAt = Date.now(); }
        await new Promise(resolve => setTimeout(resolve, 500));
        last = await state();
      }
      return last;
    };
    const products = async (ui: OpenedUiV1) => {
      if (!(await openTabV1(ui, panelTabV1("remodeling.results")))) return null;
      const values = await ui.observe('[data-ui-node-key^="remodeling-results."]', ["data-ui-node-key"]);
      const expected = ["mesh", "sparse", "dense", "trajectory", "geo"].map(id => "remodeling-results." + id);
      const selected = expected.map(id => values.find(item => item.visible && item.attributes["data-ui-node-key"] === id));
      return selected.every(Boolean) ? selected.map(item => item!.text) : null;
    };
    const beforeProducts = await products(context.a);
    const archiveBeforeA = await archive(context.a), archiveBeforeB = await archive(context.b);
    await openTabV1(context.a, runTab);
    const runIdentity = (text: string) => text.match(/(?:run|lauf)\s+(\d+)/iu)?.[1] ?? null;
    const before = await state();
    await context.a.press(runTab, "ControlOrMeta+Enter");
    const started = await waitState(REMODEL_RUN_STATE_V1.started, 30_000);
    const runId = runIdentity(started.find(item => item.visible)?.text ?? "");
    const previousId = runIdentity(before.find(item => item.visible)?.text ?? "");
    run.evidence.push(JSON.stringify({ before, started, runId }));
    if (runId !== null && runId !== previousId && started.some(item => REMODEL_RUN_STATE_V1.running.test(item.text))) {
      await context.a.press(runTab, "ControlOrMeta+Alt+Enter");
      const paused = await waitState(REMODEL_RUN_STATE_V1.paused, 15_000);
      run.evidence.push(JSON.stringify({ paused }));
      let stepped = false, resumed = false;
      if (paused.some(item => REMODEL_RUN_STATE_V1.paused.test(item.text) && runIdentity(item.text) === runId)) {
        if (await openTabV1(context.a, runTab)) {
          const progress = () => context.a.observe('[role="progressbar"][data-ui-node-key="framework.toolRun.' + runId + '.progress"]', ["aria-valuenow", "aria-valuetext"]);
          const priorProgress = await progress();
          await context.a.press(runTab, "ControlOrMeta+Alt+ArrowRight");
          const stepDeadline = Date.now() + 15_000;
          let afterStep = await progress();
          while (JSON.stringify(afterStep) === JSON.stringify(priorProgress) && Date.now() < stepDeadline) {
            context.signal.throwIfAborted();
            await new Promise(resolve => setTimeout(resolve, 500));
            afterStep = await progress();
          }
          stepped = priorProgress.length > 0 && JSON.stringify(afterStep) !== JSON.stringify(priorProgress);
          run.evidence.push(JSON.stringify({ priorProgress, afterStep }));
          await context.a.press(runTab, "ControlOrMeta+Alt+Enter");
          await openTabV1(context.a, runTab);
          const resumedState = await waitState(REMODEL_RUN_STATE_V1.resumed, 15_000);
          resumed = resumedState.some(item => REMODEL_RUN_STATE_V1.running.test(item.text) && runIdentity(item.text) === runId);
          run.evidence.push(JSON.stringify({ resumed: resumedState }));
        }
      }
      await context.a.press(runTab, "ControlOrMeta+.");
      const aborted = await waitState(REMODEL_RUN_STATE_V1.aborted, 30_000), abortedResult = await result();
      await new Promise(resolve => setTimeout(resolve, 5000));
      context.signal.throwIfAborted();
      const afterAbort = await products(context.a), peerAfterAbort = await products(context.b);
      const archiveAfterA = await archive(context.a), archiveAfterB = await archive(context.b);
      const displayedProductsUnchanged = abortObservedV1(stepped, resumed, aborted.some(item => REMODEL_RUN_STATE_V1.aborted.test(item.text) && runIdentity(item.text) === runId), beforeProducts, afterAbort, peerAfterAbort);
      const archivesUnchanged = archiveBeforeA !== null && archiveBeforeB !== null && archiveAfterA !== null && archiveAfterB !== null && archiveBytesEqualV1(archiveBeforeA.raw, archiveAfterA.raw) && archiveBytesEqualV1(archiveBeforeB.raw, archiveAfterB.raw);
      const receipt = (value: typeof archiveBeforeA) => value === null ? null : { sha256: value.sha256, bytes: value.bytes, parentBytes: value.parentBytes, members: value.members, mime: value.mime };
      run.evidence.push(JSON.stringify({ aborted, result: abortedResult, beforeProducts, afterAbort, peerAfterAbort, archiveBeforeA: receipt(archiveBeforeA), archiveBeforeB: receipt(archiveBeforeB), archiveAfterA: receipt(archiveAfterA), archiveAfterB: receipt(archiveAfterB), displayedProductsUnchanged, archivesUnchanged }));
      if (displayedProductsUnchanged && archivesUnchanged) run.status = "passed";
      await openTabV1(context.a, runTab);
    }
    if (halted(stage)) return rows;
    stage = "reconstruct-and-finalize";
    const final = row(stage);
    const beforeSecond = await state(), previousRun = runIdentity(beforeSecond.find(item => item.visible)?.text ?? "");
    await context.a.press(runTab, "ControlOrMeta+Enter");
    const completionTiming: { elapsedMs: number; state: string }[] = [];
    const observeRun = (target: { elapsedMs: number; state: string }[]) => (items: Awaited<ReturnType<typeof state>>, elapsedMs: number) => {
      const label = items.find(item => item.visible)?.text ?? "";
      if (target.at(-1)?.state !== label || elapsedMs - (target.at(-1)?.elapsedMs ?? -10_000) >= 10_000) {
        target.push({ elapsedMs: Math.round(elapsedMs), state: label });
        if (target.length > 32) target.shift();
        console.log("[remodel] Reconstruction state", label);
      }
    };
    const completion = await waitRemodelRunV1({ observe: state, matches: items => items.some(item => REMODEL_RUN_STATE_V1.complete.test(item.text) && runIdentity(item.text) !== null && runIdentity(item.text) !== previousRun), signal: context.signal, timeoutMs: REMODEL_RECONSTRUCTION_WAIT_MS, onObservation: observeRun(completionTiming) });
    const completed = completion.value;
    const completedId = runIdentity(completed.find(item => item.visible)?.text ?? "");
    const beforeFinalize = await products(context.a), peerBeforeFinalize = await products(context.b);
    const snapshotBefore = await snapshot(context.a);
    final.evidence.push(JSON.stringify({ completed, beforeFinalize, peerBeforeFinalize, completionElapsedMs: completion.elapsedMs, completionTiming }));
    if (completion.matched && completedId !== null && completedId !== previousRun && completed.some(item => REMODEL_RUN_STATE_V1.complete.test(item.text))) {
      await openTabV1(context.a, runTab);
      await context.a.press(runTab, "ControlOrMeta+Shift+Enter");
      const finalizeTiming: { elapsedMs: number; state: string }[] = [];
      const finalization = await waitRemodelRunV1({ observe: state, matches: items => items.some(item => REMODEL_RUN_STATE_V1.finalized.test(item.text) && runIdentity(item.text) === completedId), signal: context.signal, timeoutMs: REMODEL_FINALIZATION_WAIT_MS, onObservation: observeRun(finalizeTiming) });
      const finalized = finalization.value, finalResult = await result();
      const afterFinalize = await settled(() => products(context.a), value => value !== null && !same(value, beforeFinalize));
      const peerFinal = await settled(() => products(context.b), value => same(value, afterFinalize));
      const snapshotFinal = await snapshot(context.a);
      final.evidence.push(JSON.stringify({ finalized, result: finalResult, afterFinalize, peerFinal, finalizationElapsedMs: finalization.elapsedMs, finalizeTiming }));
      const displayedFinalization = finalizationObservedV1(beforeProducts, beforeFinalize, peerBeforeFinalize, afterFinalize, peerFinal, finalization.matched && finalized.some(item => REMODEL_RUN_STATE_V1.finalized.test(item.text) && runIdentity(item.text) === completedId));
      const snapshotChanged = snapshotBefore !== null && snapshotFinal !== null && !archiveBytesEqualV1(snapshotBefore.raw, snapshotFinal.raw);
      final.evidence.push(JSON.stringify({ displayedFinalization, snapshotChanged, before: snapshotBefore?.sha256 ?? null, after: snapshotFinal?.sha256 ?? null }));
      if (displayedFinalization && snapshotChanged) final.status = "passed";
      await pictureModelV1(context, "finalized", [context.a, context.b]);
      if (halted(stage)) return rows;
      stage = "mesh-and-qc-export";
      const exports = row(stage);
      try {
        const meshAction = await reachCommandV1(context.a, "exportMediaFile");
        const qcAction = await reachCommandV1(context.a, "exportQcReport");
        const meshVisible = meshAction !== null, qcVisible = qcAction !== null;
        if (meshAction !== null && qcAction !== null) {
          const mesh = await context.a.download(meshAction), qc = await context.a.download(qcAction);
          const geometry = meshDownloadWitnessV1(mesh.name, mesh.bytes, mesh.mime), report = qcDownloadWitnessV1(qc.name, qc.bytes, qc.mime);
          const rendered = afterFinalize?.[0]?.match(/(\d+)\s+(?:vertices|eckpunkte),\s*(\d+)\s+(?:triangles|dreiecke)/iu);
          const matchesFinalizedMesh = final.status === "passed" && Number(rendered?.[1]) === geometry.vertices && Number(rendered?.[2]) === geometry.triangles;
          exports.evidence.push(JSON.stringify({ geometry, report, matchesFinalizedMesh }));
          exports.status = matchesFinalizedMesh ? "passed" : "failed";
        } else {
          exports.status = "unsupported";
          exports.evidence.push(JSON.stringify({ meshVisible, qcVisible }));
        }
      } catch (error) {
        context.signal.throwIfAborted();
        exports.status = "failed";
        exports.evidence.push(String(error).slice(0, 500));
      }
      if (halted(stage)) return rows;
      stage = "undo-redo";
      const history = row(stage), undo = activeWindow + ' [data-slot="window-action-pane"] [id="action.undo"]';
      await unfold(context.a);
      if ((await context.a.observe(undo, [])).some(item => item.visible)) {
        const beforeUndo = await products(context.a);
        await context.a.click(undo);
        const afterUndo = await settled(() => products(context.a), value => value !== null && !same(value, beforeUndo));
        const peerUndo = await settled(() => products(context.b), value => same(value, afterUndo));
        const snapshotUndo = await snapshot(context.a);
        const redo = activeWindow + ' [data-slot="window-action-pane"] [id="action.redo"]';
        if ((await context.a.observe(redo, [])).some(item => item.visible)) {
          await context.a.click(redo);
          const afterRedo = await settled(() => products(context.a), value => same(value, beforeUndo));
          const peerRedo = await settled(() => products(context.b), value => same(value, afterRedo));
          const snapshotRedo = await snapshot(context.a);
          history.evidence.push(JSON.stringify({ beforeUndo, afterUndo, peerUndo, afterRedo, peerRedo }));
          const displayedProductsRestored = undoRedoObservedV1(displayedFinalization, beforeUndo, afterUndo, peerUndo, afterRedo, peerRedo);
          const snapshotsRestored = snapshotBefore !== null && snapshotFinal !== null && snapshotUndo !== null && snapshotRedo !== null && snapshotUndoRedoObservedV1(snapshotBefore.raw, snapshotFinal.raw, snapshotUndo.raw, snapshotRedo.raw);
          history.evidence.push(JSON.stringify({ displayedProductsRestored, snapshotsRestored, snapshots: [snapshotBefore, snapshotFinal, snapshotUndo, snapshotRedo].map(value => value === null ? null : { sha256: value.sha256, bytes: value.bytes }) }));
          if (displayedProductsRestored && snapshotsRestored) history.status = "passed";
        } else history.status = "unsupported";
      } else history.status = "unsupported";
    }
  }
  return rows;
  } catch (error) {
    context.signal.throwIfAborted();
    row(stage).status = "failed";
    row(stage).evidence.push(String(error).slice(0, 500));
    return rows;
  }
}

