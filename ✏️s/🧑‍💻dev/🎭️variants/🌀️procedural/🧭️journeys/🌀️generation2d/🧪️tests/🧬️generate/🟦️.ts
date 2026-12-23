/** 🧭️ The `generate` journey of generation2d: a new generation gets its own width and preview, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import fixture from "../../../../../../🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };
import { requireRectangleV1 } from "../🔬️canvas/🟦️.ts";

const verify = {
  "generated-rectangle": (page: MatrixPageV1) => requireRectangleV1(page, "generation2d.play.generate-preview", fixture.steps.find(step => step.action === "apply")!.width, fixture.height),
};

const verifiers = { verify };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "generate", test, verifiers);
