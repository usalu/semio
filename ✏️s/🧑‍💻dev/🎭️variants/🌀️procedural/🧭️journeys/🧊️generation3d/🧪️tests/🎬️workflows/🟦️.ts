/** 🎬️ Page observations and gestures of the generation3d workflow journeys that the matrix has no step for. Each verifier is retried by the matrix until it returns or the step expires, so every gesture advances by at most one action per call.
 * @see ./🧬️schema/🔣️.json */
import type { MatrixPageV1, MatrixVerifierV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { productLabelCataloguesV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🏷️catalogues/🟦️.ts";
import expected from "./🔣️.json" with { type: "json" };

/** 🧊️ One mounted world: its meshes and placed instances. */
export type WorkflowSceneV1 = Readonly<{ meshes: readonly { id: string; data?: unknown }[]; instances: readonly { id: string; meshId: string; position?: readonly number[]; scale?: readonly number[] }[] }>;
/** 🚦️ The evaluation status of every widget of the open document. */
export type WorkflowStatusV1 = Readonly<Record<string, { status?: string }>>;
/** 📦️ An axis-aligned box. */
export type WorkflowBoundsV1 = Readonly<{ min: readonly number[]; max: readonly number[] }>;

const coordinates = (value: unknown, key = ""): number[][] => Array.isArray(value)
  ? /position|edge|line|point/iu.test(key) && value.length >= 6 && value.length % 3 === 0 && value.every(item => typeof item === "number" && Number.isFinite(item)) ? [value as number[]] : value.flatMap(item => coordinates(item, key))
  : value !== null && typeof value === "object" ? Object.entries(value).flatMap(([name, item]) => coordinates(item, name)) : [];

/** 📐️ The bounds of the placed instances of the widgets `node` (all widgets when omitted), or `undefined` when they show no geometry. */
export function sceneBoundsV1(scene: WorkflowSceneV1, node?: string): WorkflowBoundsV1 | undefined {
  const min = [Infinity, Infinity, Infinity], max = [-Infinity, -Infinity, -Infinity];
  for (const instance of scene.instances) {
    if (node !== undefined && !instance.id.startsWith(`${node}@`)) continue;
    const mesh = scene.meshes.find(candidate => candidate.id === instance.meshId);
    for (const values of coordinates(mesh?.data)) values.forEach((value, index) => {
      const axis = index % 3, placed = value * (instance.scale?.[axis] ?? 1) + (instance.position?.[axis] ?? 0);
      min[axis] = Math.min(min[axis]!, placed);
      max[axis] = Math.max(max[axis]!, placed);
    });
  }
  return min.every(Number.isFinite) ? { min, max } : undefined;
}

/** 📏️ Requires the sorted extents of one widget's geometry. */
export function assertExtentsV1(scene: WorkflowSceneV1, node: string, extents: readonly number[], tolerance: number = expected.tolerance): void {
  const bounds = sceneBoundsV1(scene, node);
  if (!bounds) throw Error(`no visible geometry of ${node}`);
  const actual = bounds.max.map((value, axis) => value - bounds.min[axis]!).sort((a, b) => a - b);
  if ([...extents].sort((a, b) => a - b).some((value, axis) => Math.abs(value - actual[axis]!) > tolerance)) throw Error(`${node} has extents ${actual.join(" ")}, expected ${extents.join(" ")}`);
}

/** 🧱️ Requires one widget's geometry to be the separate solids `boxes`: no vertex outside all of them, and each reaching its two extreme corners. */
export function assertSolidsV1(scene: WorkflowSceneV1, node: string, boxes: readonly WorkflowBoundsV1[]): void {
  const points = scene.instances.filter(instance => instance.id.startsWith(`${node}@`)).flatMap(instance => coordinates(scene.meshes.find(candidate => candidate.id === instance.meshId)?.data)
    .flatMap(values => Array.from({ length: values.length / 3 }, (_, point) => [0, 1, 2].map(axis => values[3 * point + axis]! * (instance.scale?.[axis] ?? 1) + (instance.position?.[axis] ?? 0)))));
  if (points.length === 0) throw Error(`no visible geometry of ${node}`);
  const stray = points.find(point => !boxes.some(box => point.every((value, axis) => value >= box.min[axis]! - expected.tolerance && value <= box.max[axis]! + expected.tolerance)));
  if (stray) throw Error(`${node} has a vertex ${stray.join(" ")} outside its solids`);
  const corner = boxes.flatMap(box => [box.min, box.max]).find(wanted => !points.some(point => point.every((value, axis) => Math.abs(value - wanted[axis]!) <= expected.tolerance)));
  if (corner) throw Error(`${node} lacks the corner ${corner.join(" ")}`);
}

/** 🚦️ Requires exactly the example's widgets, every one evaluated, and geometry of a previewed node. */
export function assertEvaluatedExampleV1(id: string, status: WorkflowStatusV1, scene: WorkflowSceneV1): void {
  const example = expected.examples.find(candidate => candidate.id === id);
  if (!example) throw Error(`unknown example ${id}`);
  const widgets = Object.keys(status).sort();
  if (JSON.stringify(widgets) !== JSON.stringify([...example.widgets].sort())) throw Error(`${id} shows the widgets ${widgets.join(" ")}`);
  const pending = widgets.filter(widget => status[widget]?.status !== "ok");
  if (pending.length > 0) throw Error(`${id} is not evaluated: ${pending.map(widget => `${widget} ${status[widget]?.status}`).join(", ")}`);
  if (!example.previews.some(node => sceneBoundsV1(scene, node))) throw Error(`${id} shows no geometry`);
}

const worlds = async (page: MatrixPageV1): Promise<WorkflowSceneV1[]> => (await page.probe<{ meshes: string | null; instances: string | null }[]>(`Array.from(document.querySelectorAll('.semio-world-3d-host[data-meshes-json][data-instances-json]')).filter(host => host.getClientRects().length > 0 && getComputedStyle(host).visibility !== 'hidden').map(host => ({meshes: host.getAttribute('data-meshes-json'), instances: host.getAttribute('data-instances-json')}))`)).map(host => ({ meshes: JSON.parse(host.meshes ?? "[]"), instances: JSON.parse(host.instances ?? "[]") }));

const statuses = async (page: MatrixPageV1): Promise<WorkflowStatusV1> => JSON.parse(await page.probe<string | null>(`document.querySelector('[role="application"][data-host-snapshot-json]')?.getAttribute('data-status-json') ?? null`) ?? "{}");

async function world(page: MatrixPageV1, require: (scene: WorkflowSceneV1) => void): Promise<void> {
  let failure: unknown = new Error("no visible 3D world");
  for (const scene of await worlds(page)) {
    try { require(scene); return; }
    catch (error) { failure = error; }
  }
  throw failure;
}

async function evaluated(page: MatrixPageV1): Promise<void> {
  const status = await statuses(page), pending = Object.entries(status).filter(([, entry]) => entry.status !== "ok");
  if (pending.length > 0) throw Error(`not evaluated: ${pending.map(([widget, entry]) => `${widget} ${entry.status}`).join(", ")}`);
}

const solid = (node: string, extents: readonly number[]): MatrixVerifierV1 => async page => { await evaluated(page); await world(page, scene => assertExtentsV1(scene, node, extents)); };

const built: MatrixVerifierV1 = async (page, signal) => {
  const widgets = Object.keys(await statuses(page)).sort().join(" ");
  if (widgets !== [expected.build.source, expected.build.target].sort().join(" ")) throw Error(`the built document holds ${widgets}`);
  await solid(expected.build.target, expected.build.connected)(page, signal);
};

const connect: MatrixVerifierV1 = async page => {
  const state = await page.probe<string>(`(() => {
    const select = name => document.querySelector('select[data-testid="flow-connect-' + name + '"]');
    const wanted = { 'source-node': ${JSON.stringify(expected.build.source)}, 'source-port': null, 'target-node': ${JSON.stringify(expected.build.target)}, 'target-port': null };
    for (const [name, value] of Object.entries(wanted)) {
      const element = select(name);
      if (!element) return 'the connection form is not open';
      const next = value ?? Array.from(element.options).find(option => option.value !== '')?.value;
      if (next === undefined || !Array.from(element.options).some(option => option.value === next)) return name + ' offers no choice';
      if (element.value === next) continue;
      Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set.call(element, next);
      element.dispatchEvent(new Event('change', { bubbles: true }));
      return 'choosing ' + name;
    }
    return 'chosen';
  })()`);
  if (state !== "chosen") throw Error(state);
};

const noFillet: MatrixVerifierV1 = async page => {
  if ((await worlds(page)).some(scene => sceneBoundsV1(scene, expected.generate.node))) throw Error("the deleted fillet is still shown");
};

const remember: MatrixVerifierV1 = async page => {
  await evaluated(page);
  const bounds = (await worlds(page)).map(scene => sceneBoundsV1(scene)).find(value => value !== undefined);
  if (!bounds) throw Error("no visible geometry to remember");
  await page.probe(`(window.__semioJourneyBounds = ${JSON.stringify(bounds)}, true)`);
};

const changed: MatrixVerifierV1 = async page => {
  await evaluated(page);
  const before = await page.probe<WorkflowBoundsV1 | null>("window.__semioJourneyBounds ?? null"), after = (await worlds(page)).map(scene => sceneBoundsV1(scene)).find(value => value !== undefined);
  if (!before || !after) throw Error("no visible geometry to compare");
  if (![...before.min, ...before.max].some((value, index) => Math.abs(value - [...after.min, ...after.max][index]!) > 0.02)) throw Error("the geometry did not change");
};

const drag = (handle: "move" | "rotate" | "scale"): MatrixVerifierV1 => async page => {
  const state = await page.probe<string>(`(() => {
    const handle = ${JSON.stringify(handle)};
    const host = Array.from(document.querySelectorAll('[data-gumball-hits]')).find(element => element.getClientRects().length > 0 && element.getAttribute('data-gumball-hits') !== '[]');
    const canvas = host?.querySelector('canvas');
    if (!canvas) return 'no gumball is shown';
    const hits = JSON.parse(host.getAttribute('data-gumball-hits'));
    const origin = hits.find(hit => hit.kind === 'origin'), x = hits.find(hit => hit.kind === 'moveX'), y = hits.find(hit => hit.kind === 'moveY');
    if (!origin || !x || !y) return 'the gumball publishes no handle positions';
    const rect = canvas.getBoundingClientRect();
    const at = (a, b) => [rect.left + origin.sx + a * (x.sx - origin.sx) + b * (y.sx - origin.sx), rect.top + origin.sy + a * (x.sy - origin.sy) + b * (y.sy - origin.sy)];
    const candidates = handle === 'move' ? [0.6, 0.75, 0.45, 0.9].map(t => at(t, 0))
      : handle === 'scale' ? [0, 0.04, -0.04].map(t => at(t, 0))
      : [45, 135, 225, 315, 20, 70, 110, 160].flatMap(degrees => [1.247, 1.22, 1.275].map(r => at(r * Math.cos(degrees * Math.PI / 180), r * Math.sin(degrees * Math.PI / 180))));
    const send = (type, point, buttons) => canvas.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, composed: true, pointerId: 1, pointerType: 'mouse', isPrimary: true, button: type === 'pointermove' ? -1 : 0, buttons, clientX: point[0], clientY: point[1] }));
    const all = window.__semioJourneyDrag ??= {};
    const run = all[handle] ??= { index: 0, hovered: false, step: 0, from: null };
    if (run.from === null) {
      const hit = host.getAttribute('data-gumball-handle-hit') ?? '';
      if (run.hovered && hit.startsWith(handle)) run.from = candidates[(run.index - 1) % candidates.length];
      else { send('pointermove', candidates[run.index % candidates.length], 0); run.index += 1; run.hovered = true; return 'looking for the ' + handle + ' handle'; }
    }
    const to = step => [run.from[0] + 20 * step, run.from[1] - 14 * step];
    if (run.step === 0) send('pointerdown', run.from, 1);
    else if (run.step < 4) send('pointermove', to(run.step), 1);
    else { send('pointerup', to(3), 0); delete all[handle]; return 'dragged'; }
    run.step += 1;
    return 'dragging the ' + handle + ' handle';
  })()`);
  if (state !== "dragged") throw Error(state);
};

const armImport: MatrixVerifierV1 = async page => {
  await page.probe(`(() => {
    if (window.__semioJourneyFileClick) return true;
    const click = window.__semioJourneyFileClick = HTMLInputElement.prototype.click;
    HTMLInputElement.prototype.click = function () { if (this.type === 'file') window.__semioJourneyFile = this; else click.call(this); };
    return true;
  })()`);
};

const deliver = (file: string, lines: readonly string[]): MatrixVerifierV1 => async page => {
  const delivered = await page.probe<boolean>(`(() => {
    const input = window.__semioJourneyFile;
    if (!input) return false;
    const transfer = new DataTransfer();
    transfer.items.add(new File([${JSON.stringify(lines.join("\n") + "\n")}], ${JSON.stringify(file)}));
    input.files = transfer.files;
    input.dispatchEvent(new Event('change'));
    HTMLInputElement.prototype.click = window.__semioJourneyFileClick;
    delete window.__semioJourneyFile;
    delete window.__semioJourneyFileClick;
    return true;
  })()`);
  if (!delivered) throw Error("the import opened no file picker");
};

const commit = (role: "spinbutton" | "textbox", id: string, text: () => string): MatrixVerifierV1 => async (page, signal) => {
  await page.act({ role, id }, { kind: "fill", text: text() }, signal);
  await page.act({ role, id }, { kind: "press", key: "Tab" }, signal);
};

const { union, spline, step, sweep } = expected.documents;

const unionSolid: MatrixVerifierV1 = async page => { await evaluated(page); await world(page, scene => assertExtentsV1(scene, union.node, union.extents, union.tolerance)); };

const sweptSolid: MatrixVerifierV1 = async page => { await evaluated(page); await world(page, scene => assertExtentsV1(scene, sweep.node, sweep.extents, sweep.tolerance)); };

const stepSolids: MatrixVerifierV1 = async page => { await evaluated(page); await world(page, scene => assertSolidsV1(scene, step.node, step.solids)); };

/** 📚️ The bundled examples with their English and German picker labels, read from the product sources. */
export function exampleLabelsV1(workspace: string): ReadonlyMap<string, Readonly<{ en: string; de: string }>> {
  const catalogue = productLabelCataloguesV1(workspace, { examples: { kind: "rust-examples", directory: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples" } });
  const rows = (lang: "en" | "de") => (catalogue.examples!(lang) as { examples: readonly { id: string; label: { native: Record<"en" | "de", string> } }[] }).examples;
  return new Map(rows("en").map(row => [row.id, row.label.native]));
}

const example = (id: string): MatrixVerifierV1 => async (page, signal) => {
  const label = exampleLabelsV1(findWorkspaceRoot()).get(id);
  if (!label) throw Error(`unknown example ${id}`);
  const pattern = `^(?:${[label.en, label.de].map(text => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")).join("|")})$`;
  const picker = { role: "combobox", id: "playground.navbar.fixture" }, option = { role: "option", pattern };
  if (!new RegExp(pattern, "u").test((await page.read(picker)).text)) {
    const open = await page.count(option) > 0;
    await page.act(open ? option : picker, { kind: "click" }, signal);
    throw Error(`choosing ${id}`);
  }
  const status = await statuses(page);
  await world(page, scene => assertEvaluatedExampleV1(id, status, scene));
};

/** 🔎️ Every verifier of the workflow journeys, by the id its matrix step names. */
export const workflowVerifiersV1: Readonly<Record<string, MatrixVerifierV1>> = {
  "connect-nodes": connect,
  "connected-solid": built,
  "value-changed": solid(expected.generate.node, expected.build.edited),
  "generation-initial": solid(expected.generate.node, expected.generate.initial),
  "generation-changed": solid(expected.generate.node, expected.generate.changed),
  "fillet-absent": noFillet,
  "remember-geometry": remember,
  "geometry-changed": changed,
  "drag-move": drag("move"),
  "drag-rotate": drag("rotate"),
  "drag-scale": drag("scale"),
  "arm-import": armImport,
  "deliver-import": deliver(expected.imported.file, expected.imported.lines),
  "deliver-union": deliver(union.file, union.lines),
  "union-solid": unionSolid,
  "deliver-spline": deliver(spline.file, spline.lines),
  "set-spline-point": commit("spinbutton", `procedural-play-inspector.input.points.${spline.points - 1}.x.input`, () => spline.x),
  "spline-curve": solid(spline.node, spline.extents),
  "deliver-sweep": deliver(sweep.file, sweep.lines),
  "set-sweep-point": commit("spinbutton", `procedural-play-inspector.input.points.${sweep.points - 1}.x.input`, () => sweep.x),
  "swept-solid": sweptSolid,
  "deliver-step": deliver(step.file, step.lines),
  "paste-step": commit("textbox", "procedural-play-inspector.input.data.input", () => readFileSync(join(findWorkspaceRoot(), step.source), "utf8")),
  "step-solids": stepSolids,
  "imported-solid": solid(expected.imported.node, expected.imported.extents),
  ...Object.fromEntries(expected.examples.map(row => [`example-${row.id}`, example(row.id)])),
};
