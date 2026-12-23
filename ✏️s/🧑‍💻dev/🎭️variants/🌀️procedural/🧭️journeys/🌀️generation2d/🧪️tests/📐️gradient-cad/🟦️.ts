/** 🧭️ The `gradient-cad` journey of generation2d: a gradient drawing downloaded as PNG and DXF with the reported DXF loss, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { requireGradientLossV1, requireGradientWiredV1, verifyGradientDownloadV1 } from "../🌈️gradient/📐️files.ts";

const verifiers = { verifyDownload: verifyGradientDownloadV1, verify: { "gradient-wired": requireGradientWiredV1, "gradient-loss-reported": requireGradientLossV1 } };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "gradient-cad", test, verifiers);
