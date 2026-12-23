/** 🧭️ The `empty-export` journey of generation2d: a drawing built from an empty document, wired into Preview and Export by keyboard, exported and disconnected, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeFlowGraphV1 } from "../🔬️canvas/🟦️.ts";
import { verifyBuiltRectangleSvgV1 } from "./📐️svg.ts";

async function requireOutputs(page: MatrixPageV1, count: number): Promise<void> {
  const wires = (await probeFlowGraphV1(page))?.synapses ?? [];
  if (wires.length !== count || wires.some(wire => !wire.from.startsWith("draw_shape_rect_")) || new Set(wires.map(wire => wire.to)).size !== count) throw Error(`Expected ${count} wires from the rectangle into outputs: ${JSON.stringify(wires)}`);
}

const verify = {
  "outputs-wired": (page: MatrixPageV1) => requireOutputs(page, 2),
  "one-wire-left": (page: MatrixPageV1) => requireOutputs(page, 1),
};

const verifiers = { verify, verifyDownload: verifyBuiltRectangleSvgV1 };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "empty-export", test, verifiers);
