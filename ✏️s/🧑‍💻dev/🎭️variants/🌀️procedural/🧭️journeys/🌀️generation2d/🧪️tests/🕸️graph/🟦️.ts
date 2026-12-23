/** 🕸️ What the graph gesture journeys require of the flow graph and of the generation preview. */
import type { MatrixPageV1, MatrixVerifierV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeInkBoundsV1 } from "../🔬️canvas/🟦️.ts";
import { probeFlowOutlineV1, type FlowOutlineV1 } from "../🧮️operators/🟦️.ts";

const RECT = "draw.shape.rect";
const CIRCLE = "draw.shape.circle";
const TRANSLATE = "draw.xform.translate";

function kinds(graph: FlowOutlineV1): string {
  return graph.widgets.map(widget => widget.neuronKind ?? widget.kind).sort().join(" ");
}

function wires(graph: FlowOutlineV1): string {
  const kind = (id: string) => graph.widgets.find(widget => widget.id === id)?.neuronKind;
  return graph.synapses.map(wire => `${kind(wire.from)}>${kind(wire.to)}`).sort().join(" ");
}

function requireGraph(widgets: readonly string[], connected?: readonly string[]): MatrixVerifierV1 {
  return async page => {
    const graph = await probeFlowOutlineV1(page);
    if (kinds(graph) !== [...widgets].sort().join(" ") || (connected && wires(graph) !== [...connected].sort().join(" "))) throw Error(`Unexpected graph: ${kinds(graph)} | ${wires(graph)}`);
  };
}

function requireCount(count: number): MatrixVerifierV1 {
  return async page => {
    const graph = await probeFlowOutlineV1(page);
    if (graph.widgets.length !== count) throw Error(`Expected ${count} widgets, found ${graph.widgets.length}`);
  };
}

const wired = `${RECT}>${TRANSLATE}`;

/** 🧰️ The verifiers of duplicate, group, rename, ungroup, reconnect, copy and paste and the large document. */
export function graphVerifiersV1(): Readonly<{ verify: Readonly<Record<string, MatrixVerifierV1>> }> {
  return {
    verify: {
      "pair-wired": requireGraph([RECT, TRANSLATE], [wired]),
      "one-node-duplicated": requireGraph([RECT, RECT, TRANSLATE]),
      "pair-duplicated": requireGraph([RECT, RECT, TRANSLATE, TRANSLATE], [wired, wired]),
      grouped: requireGraph(["cluster"]),
      async renamed(page: MatrixPageV1) {
        const names = (await probeFlowOutlineV1(page)).widgets.map(widget => widget.name ?? "");
        if (names.length !== 1 || !names[0]!.includes("7")) throw Error(`The cluster was not renamed: ${JSON.stringify(names)}`);
      },
      ungrouped: requireGraph([RECT, TRANSLATE], [wired]),
      "fed-by-rectangle": requireGraph([RECT, CIRCLE, TRANSLATE], [wired]),
      unwired: requireGraph([RECT, CIRCLE, TRANSLATE], []),
      "fed-by-circle": requireGraph([RECT, CIRCLE, TRANSLATE], [`${CIRCLE}>${TRANSLATE}`]),
      "widgets-8": requireCount(8),
      "widgets-16": requireCount(16),
      "widgets-32": requireCount(32),
      async "generated-preview"(page: MatrixPageV1) {
        const ink = await probeInkBoundsV1(page, "generation2d.play.generate-preview");
        if (ink === null || Math.abs(ink[2] - 35) > 1.5) throw Error(`The edited width is not painted (ink: ${JSON.stringify(ink)})`);
      },
    },
  };
}
