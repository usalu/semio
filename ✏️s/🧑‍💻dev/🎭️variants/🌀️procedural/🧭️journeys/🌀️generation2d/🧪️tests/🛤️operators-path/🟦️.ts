/** 🧭️ The `operators-path` journey of generation2d: Start Path, Line To, Offset Path and Mirror built from an empty document, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeInkBoundsV1 } from "../🔬️canvas/🟦️.ts";

const verify = {
  async "mirrored-path"(page: MatrixPageV1) {
    const ink = await probeInkBoundsV1(page, "generation2d.play.preview");
    if (ink === null || ink[0] > -8 || ink[2] < 8 || ink[0] < -13 || ink[2] > 13 || ink[3] - ink[1] < 2 || ink[3] - ink[1] > 6) throw Error(`The offset and mirrored path is not painted on both sides (ink: ${JSON.stringify(ink)})`);
  },
};

const verifiers = { verify };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "operators-path", test, verifiers);
