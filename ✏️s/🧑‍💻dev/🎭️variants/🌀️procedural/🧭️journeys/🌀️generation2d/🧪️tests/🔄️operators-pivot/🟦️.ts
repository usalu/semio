/** 🧭️ The `operators-pivot` journey of generation2d: a rectangle rotated by a typed angle around a typed pivot, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeInkBoundsV1 } from "../🔬️canvas/🟦️.ts";

const verify = {
  async "pivoted-rectangle"(page: MatrixPageV1) {
    const ink = await probeInkBoundsV1(page, "generation2d.play.preview");
    if (ink === null || ink[0] < -2 || ink[2] < 37 || ink[2] > 42 || ink[1] > -8 || ink[1] < -12 || ink[3] < 8 || ink[3] > 12) throw Error(`The rectangle is not rotated around its pivot (ink: ${JSON.stringify(ink)})`);
  },
};

const verifiers = { verify };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "operators-pivot", test, verifiers);
