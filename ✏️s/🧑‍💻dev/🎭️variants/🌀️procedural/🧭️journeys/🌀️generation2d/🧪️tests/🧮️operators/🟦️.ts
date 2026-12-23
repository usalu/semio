/** 🧮️ One verifier per draw operator, driven by the operator table: the node has its result, no problem is listed and the preview ink stays inside, and reaches, what the operators of the graph draw.
 * @see ./🧫️fixtures/🔣️.json */
import type { MatrixPageV1, MatrixVerifierV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeInkBoundsV1 } from "../🔬️canvas/🟦️.ts";
import table from "./🧫️fixtures/🔣️.json" with { type: "json" };

/** 📇️ What one operator results in and draws with its defaults, in drawing units. */
export type OperatorExpectationV1 = Readonly<{ results: readonly string[]; within?: readonly number[]; size?: readonly number[] }>;
/** 🕸️ The mounted flow graph: its widgets, wires, the outline text of every node and the listed problems. */
export type FlowOutlineV1 = Readonly<{ widgets: readonly Readonly<{ id: string; kind: string; neuronKind?: string; name?: string }>[]; synapses: readonly Readonly<{ from: string; to: string }>[]; rows: Readonly<Record<string, string>>; problems: string | null }>;

const OPERATORS: Readonly<Record<string, OperatorExpectationV1>> = table;
const TOLERANCE = 2;

/** 🔎️ Reads the flow window of the mounted editor. */
export async function probeFlowOutlineV1(page: MatrixPageV1): Promise<FlowOutlineV1> {
  const graph = await page.probe<FlowOutlineV1 | null>(`(()=>{const host=document.querySelector('[data-surface-id="generation2d.play.main"][data-host-snapshot-json]');if(!host)return null;const snapshot=JSON.parse(host.getAttribute("data-host-snapshot-json"));const rows={};for(const row of host.querySelectorAll("li[data-graph-outline-node]"))rows[row.getAttribute("data-graph-outline-node")]=row.querySelector("button").textContent;return{widgets:snapshot.widgets,synapses:snapshot.synapses,rows,problems:host.querySelector("[data-graph-problems]")?.textContent??null};})()`);
  if (!graph) throw Error("The flow graph is not mounted");
  return graph;
}

/** 🖼️ Requires the node of `operator` to have its result and the preview to show what the graph draws. */
export async function requireOperatorV1(page: MatrixPageV1, operator: string): Promise<void> {
  const graph = await probeFlowOutlineV1(page);
  const nodes = graph.widgets.filter(widget => widget.neuronKind === operator);
  if (nodes.length !== 1) throw Error(`Expected one ${operator} node, found ${nodes.length}`);
  if (graph.problems !== null) throw Error(`The graph lists problems: ${graph.problems}`);
  const row = graph.rows[nodes[0]!.id] ?? "";
  const absent = OPERATORS[operator]!.results.filter(result => !row.includes(result));
  if (absent.length > 0) throw Error(`${operator} lacks ${absent.join(", ")}: ${row}`);
  const drawn = graph.widgets.flatMap(widget => (widget.neuronKind && OPERATORS[widget.neuronKind]?.within ? [OPERATORS[widget.neuronKind]!] : []));
  const ink = await probeInkBoundsV1(page, "generation2d.play.preview");
  if (drawn.length === 0) {
    if (ink !== null) throw Error(`The preview still shows ink ${JSON.stringify(ink)}`);
    return;
  }
  const edge = (index: number, pick: (...values: number[]) => number) => pick(...drawn.map(entry => entry.within![index]!));
  const least = (index: number) => Math.max(0, ...drawn.map(entry => entry.size?.[index] ?? 0));
  if (ink === null || ink[0] < edge(0, Math.min) - TOLERANCE || ink[1] < edge(1, Math.min) - TOLERANCE || ink[2] > edge(2, Math.max) + TOLERANCE || ink[3] > edge(3, Math.max) + TOLERANCE || ink[2] - ink[0] < least(0) || ink[3] - ink[1] < least(1)) {
    throw Error(`The preview of ${operator} is wrong (ink: ${JSON.stringify(ink)})`);
  }
}

/** 🧰️ The verifiers `op-<operator>` of every table entry. */
export function operatorVerifiersV1(): Readonly<{ verify: Readonly<Record<string, MatrixVerifierV1>> }> {
  return { verify: Object.fromEntries(Object.keys(OPERATORS).map(operator => [`op-${operator.slice("draw.".length).replaceAll(".", "-").toLowerCase()}`, (page: MatrixPageV1) => requireOperatorV1(page, operator)])) };
}
