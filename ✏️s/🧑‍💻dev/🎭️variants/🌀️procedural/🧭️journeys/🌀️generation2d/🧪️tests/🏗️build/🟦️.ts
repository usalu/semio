/** 🧭️ The `build` journey of generation2d: a drawing built from an empty document with the catalogue and the keyboard connection form, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeFlowGraphV1, probeRectangleEdgesV1, requireRectangleV1 } from "../🔬️canvas/🟦️.ts";

const PREVIEW = "generation2d.play.preview";

async function requireGraph(page: MatrixPageV1, widgets: readonly string[], wires: readonly string[]): Promise<void> {
  const graph = await probeFlowGraphV1(page);
  const found = JSON.stringify(graph && [graph.widgets.map(widget => widget.id), graph.synapses.map(wire => `${wire.from}>${wire.to}.${wire.toPort}`)]);
  if (found !== JSON.stringify([widgets, wires])) throw Error(`Unexpected flow graph ${found}`);
}

const nodes = ["slider_2", "draw_shape_rect_2"];
const verify = {
  "empty-graph": (page: MatrixPageV1) => requireGraph(page, [], []),
  "unwired-graph": (page: MatrixPageV1) => requireGraph(page, nodes, []),
  async "narrow-rectangle"(page: MatrixPageV1) {
    await requireGraph(page, nodes, ["slider_2>draw_shape_rect_2.width"]);
    const narrow = await probeRectangleEdgesV1(page, PREVIEW, 3, 10);
    const wide = await probeRectangleEdgesV1(page, PREVIEW, 10, 10);
    if (narrow === null || wide === null || narrow[3]! < 4 || wide[3]! >= 4) throw Error(`The rectangle is not 3 wide (right edge contrasts: ${narrow?.[3]} at 3, ${wide?.[3]} at 10)`);
  },
  "wide-rectangle": (page: MatrixPageV1) => requireRectangleV1(page, PREVIEW, 10, 10),
};

const verifiers = { verify };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "build", test, verifiers);
