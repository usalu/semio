/** 🧭️ The `examples` journey of generation2d, in English and German, on this agent's serve instance.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import fixture from "../../../../../../🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };
import { requireRectangleV1 } from "../🔬️canvas/🟦️.ts";

async function verifyDemoRectangle(page: MatrixPageV1, signal: AbortSignal): Promise<void> {
  const width = fixture.steps.find(step => step.action === "initial")!.width;
  signal.throwIfAborted();
  await requireRectangleV1(page, "generation2d.view.preview", width, fixture.height);
}

const verifiers = { verify: { "demo-rectangle": verifyDemoRectangle } };
await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "examples", test, verifiers);
