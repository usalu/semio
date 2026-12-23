/** 🧭️ The `gradient-page` journey of generation2d: a gradient drawing downloaded as SVG and PDF, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { requireGradientWiredV1, verifyGradientDownloadV1 } from "../🌈️gradient/📐️files.ts";

const verifiers = { verifyDownload: verifyGradientDownloadV1, verify: { "gradient-wired": requireGradientWiredV1 } };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "gradient-page", test, verifiers);
