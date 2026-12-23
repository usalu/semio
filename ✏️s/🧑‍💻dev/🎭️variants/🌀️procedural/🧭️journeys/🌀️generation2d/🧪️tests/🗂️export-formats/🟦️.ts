/** 🧭️ The `export-formats` journey of generation2d: export the Demo as SVG, PDF, PNG and DXF and read every file, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { exportVerifiersV1 } from "./📐️files.ts";

const verifiers = exportVerifiersV1();
await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "export-formats", test, verifiers);
