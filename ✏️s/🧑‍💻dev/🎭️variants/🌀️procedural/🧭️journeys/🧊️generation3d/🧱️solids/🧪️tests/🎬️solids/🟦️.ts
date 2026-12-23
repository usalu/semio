/** 🧱️ Page observations and gestures of the generation3d solid modelling journeys. Every number is read where the user sees it: the output row of the selected node in the inspector. Each verifier is retried by the matrix until it returns or the step expires, so every gesture advances by at most one action per call.
 * @see ./🧬️schema/🔣️.json */
import type { MatrixPageV1, MatrixVerifierV1 } from "../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { sceneBoundsV1, type WorkflowSceneV1 } from "../../../🧪️tests/🎬️workflows/🟦️.ts";
import expected from "./🔣️.json" with { type: "json" };

/** 🔢️ The number an inspector output row `label: value` shows; `undefined` while it shows a status instead. */
export function shownNumberV1(text: string): number | undefined {
  const found = /:\s*(-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?)\s*$/u.exec(text.trim());
  return found ? Number(found[1]) : undefined;
}

/** ⚖️ Requires a shown number within the relative tolerance of the expected one. */
export function assertShownV1(text: string | null, value: number, tolerance: number): void {
  const shown = text === null ? undefined : shownNumberV1(text);
  if (shown === undefined) throw Error(`no number is shown: ${text ?? "no output row"}`);
  if (Math.abs(shown - value) > tolerance * Math.max(1, Math.abs(value))) throw Error(`shown ${shown}, expected ${value}`);
}

const row = (page: MatrixPageV1, suffix: string): Promise<string | null> => page.probe<string | null>(`(() => {
  const found = Array.from(document.querySelectorAll('[role="treeitem"]')).find(element => element.getClientRects().length > 0 && [element.getAttribute('data-ui-node-key'), element.id].some(key => key?.endsWith(${JSON.stringify("procedural-play-inspector." + suffix)})));
  return found ? found.textContent : null;
})()`);

/** 🎯️ Brings `node` into the inspector: opens the artifact panel, picks its row, opens the inspection panel. */
async function inspect(page: MatrixPageV1, node: string, signal: AbortSignal): Promise<void> {
  const shown = await row(page, "id");
  if (shown !== null && shown.trim().endsWith(node)) return;
  const picked = await page.probe<string | null>("window.__semioJourneyPicked ?? null"), target = { role: "treeitem", rowKey: `n:${node}` };
  const inspection = { role: "button", id: "framework.panel.inspection" };
  if (picked === node && shown === null && await page.count(inspection) === 1) {
    await page.act(inspection, { kind: "click" }, signal);
    await page.probe("(window.__semioJourneyPicked = null, true)");
  } else if (await page.count(target) === 1) {
    await page.act(target, { kind: "click" }, signal);
    await page.probe(`(window.__semioJourneyPicked = ${JSON.stringify(node)}, true)`);
  } else await page.act({ role: "button", id: "framework.panel.artifact" }, { kind: "click" }, signal);
  throw Error(`selecting ${node}`);
}

const read = (reading: { node: string; port: string; value: number; tolerance: number }): MatrixVerifierV1 => async (page, signal) => {
  await inspect(page, reading.node, signal);
  assertShownV1(await row(page, `output.${reading.port}`), reading.value, reading.tolerance);
};

const worlds = async (page: MatrixPageV1): Promise<WorkflowSceneV1[]> => (await page.probe<{ meshes: string | null; instances: string | null }[]>(`Array.from(document.querySelectorAll('.semio-world-3d-host[data-meshes-json][data-instances-json]')).filter(host => host.getClientRects().length > 0).map(host => ({meshes: host.getAttribute('data-meshes-json'), instances: host.getAttribute('data-instances-json')}))`)).map(host => ({ meshes: JSON.parse(host.meshes ?? "[]"), instances: JSON.parse(host.instances ?? "[]") }));

const bounds = (wanted: { node: string; min: readonly number[]; max: readonly number[] }): MatrixVerifierV1 => async page => {
  const found = (await worlds(page)).map(scene => sceneBoundsV1(scene, wanted.node)).find(value => value !== undefined);
  if (!found) throw Error(`no visible geometry of ${wanted.node}`);
  const actual = [...found.min, ...found.max];
  if ([...wanted.min, ...wanted.max].some((value, index) => Math.abs(value - actual[index]!) > 0.05)) throw Error(`${wanted.node} spans ${actual.join(" ")}`);
};

const computeStatus = (page: MatrixPageV1) => page.probe<{ phase: string | null; busy: boolean; cancellable: boolean; text: string } | null>(`(() => {
  const pane = Array.from(document.querySelectorAll('[data-slot="world-compute-status"]')).find(element => element.getClientRects().length > 0);
  return pane ? { phase: pane.getAttribute('data-compute-phase'), busy: pane.getAttribute('aria-busy') === 'true', cancellable: pane.hasAttribute('data-compute-cancellable'), text: pane.querySelector('[data-slot="world-compute-phase"]')?.textContent ?? '' } : null;
})()`);

const running: MatrixVerifierV1 = async page => {
  const status = await computeStatus(page);
  if (!status?.busy || !status.cancellable || status.text.trim() === "") throw Error(`no cancellable running computation is shown: ${JSON.stringify(status)}`);
};

const cancelled: MatrixVerifierV1 = async page => {
  const status = await computeStatus(page);
  if (status?.phase !== "cancelled" || status.busy) throw Error(`the computation is not shown as cancelled: ${JSON.stringify(status)}`);
};

type Graph = Readonly<{ synapses: readonly unknown[]; layout: Readonly<Record<string, Readonly<{ x: number; y: number }>>> }>;
const GRAPH = `document.querySelector('[role="application"][data-host-snapshot-json]')`;
const graph = async (page: MatrixPageV1): Promise<Graph> => {
  const json = await page.probe<string | null>(`${GRAPH}?.getAttribute('data-host-snapshot-json') ?? null`);
  if (json === null) throw Error("no flow graph is shown");
  return JSON.parse(json) as Graph;
};
const wires = (count: number): MatrixVerifierV1 => async page => {
  const found = (await graph(page)).synapses.length;
  if (found !== count) throw Error(`the graph holds ${found} wires, expected ${count}`);
};

const disconnect: MatrixVerifierV1 = async (page, signal) => {
  if ((await graph(page)).synapses.length === 0) return;
  await page.probe(`(document.querySelector('[data-testid="flow-connect-disconnect"]')?.click(), true)`);
  await wires(0)(page, signal);
};

const nudged = (offset: number): MatrixVerifierV1 => async page => {
  const { node } = expected.nudge, now = (await graph(page)).layout[node]?.x, before = await page.probe<number | null>("window.__semioJourneyNudge ?? null");
  if (before === null || now === undefined || Math.abs(now - before - offset) > 0.001) throw Error(`${node} is at ${now}, started at ${before}`);
};

const nudge: MatrixVerifierV1 = async (page, signal) => {
  const { node, step } = expected.nudge;
  if (await page.probe<number | null>("window.__semioJourneyNudge ?? null") === null) {
    await inspect(page, node, signal);
    const start = (await graph(page)).layout[node]?.x;
    if (start === undefined) throw Error(`${node} has no position`);
    await page.probe(`(() => { const surface = ${GRAPH}; surface.focus(); surface.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', altKey: true, bubbles: true, cancelable: true })); window.__semioJourneyNudge = ${start}; return true; })()`);
  }
  await nudged(step)(page, signal);
};

const connect: MatrixVerifierV1 = async page => {
  const state = await page.probe<string>(`(() => {
    const wanted = { 'source-node': ${JSON.stringify(expected.connection.source)}, 'source-port': null, 'target-node': ${JSON.stringify(expected.connection.target)}, 'target-port': null };
    for (const [name, value] of Object.entries(wanted)) {
      const element = document.querySelector('select[data-testid="flow-connect-' + name + '"]');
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

/** 🔎️ Every verifier of the solid modelling journeys, by the id its matrix step names. */
export const solidVerifiersV1: Readonly<Record<string, MatrixVerifierV1>> = {
  ...Object.fromEntries(Object.entries(expected.readings).map(([id, reading]) => [`read-${id}`, read(reading)])),
  ...Object.fromEntries(Object.entries(expected.selections).map(([id, node]) => [`select-${id}`, ((page, signal) => inspect(page, node, signal)) satisfies MatrixVerifierV1])),
  ...Object.fromEntries(Object.entries(expected.extents).map(([id, wanted]) => [`bounds-${id}`, bounds(wanted)])),
  running,
  cancelled,
  disconnect,
  wired: wires(1),
  nudge,
  "nudge-undone": nudged(0),
  connect,
};
