/** 🧭️ The `operators-star` journey of generation2d: a star and its offset outline built from an empty document, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeInkBoundsV1 } from "../🔬️canvas/🟦️.ts";

const verify = {
  async "offset-star"(page: MatrixPageV1) {
    const ink = await probeInkBoundsV1(page, "generation2d.play.preview");
    if (ink === null || Math.max(-ink[0], -ink[1], ink[2], ink[3]) < 11 || ink.some(edge => Math.abs(edge) > 20) || ink[0] > -8 || ink[2] < 8) throw Error(`The offset star is not painted (ink: ${JSON.stringify(ink)})`);
  },
};

const verifiers = { verify };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "operators-star", test, verifiers);
