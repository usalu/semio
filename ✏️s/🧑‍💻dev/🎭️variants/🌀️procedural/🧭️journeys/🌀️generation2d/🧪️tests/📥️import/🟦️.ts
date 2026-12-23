/** 📥️ What an imported SVG or DXF drawing must leave in the graph and the preview. */
import type { MatrixPageV1, MatrixVerifierV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeInkBoundsV1 } from "../🔬️canvas/🟦️.ts";
import { probeFlowOutlineV1 } from "../🧮️operators/🟦️.ts";

async function imported(page: MatrixPageV1): Promise<void> {
  const graph = await probeFlowOutlineV1(page);
  const sources = graph.widgets.filter(widget => widget.neuronKind === "draw.io.scene");
  const notes = graph.widgets.filter(widget => widget.kind === "inputNote");
  if (sources.length !== 1 || notes.length !== 1 || graph.problems !== null || !graph.rows[sources[0]!.id]?.includes("(draw.drawing)")) throw Error(`The imported drawing is not evaluated: ${JSON.stringify(graph.rows)} ${graph.problems ?? ""}`);
  const ink = await probeInkBoundsV1(page, "generation2d.play.preview");
  if (ink === null || ink[0] < -2 || ink[1] < -2 || ink[2] > 22 || ink[3] > 22 || ink[2] - ink[0] < 14 || ink[3] - ink[1] < 10) throw Error(`The imported rectangle is not painted (ink: ${JSON.stringify(ink)})`);
}

/** 🧰️ The verifiers of both import journeys. */
export function importVerifiersV1(): Readonly<{ verify: Readonly<Record<string, MatrixVerifierV1>> }> {
  return {
    verify: {
      "imported-svg": imported,
      "imported-dxf": imported,
      async "import-undone"(page: MatrixPageV1) {
        const graph = await probeFlowOutlineV1(page);
        if (graph.widgets.length !== 0) throw Error(`Undo left ${graph.widgets.length} widgets`);
      },
    },
  };
}
