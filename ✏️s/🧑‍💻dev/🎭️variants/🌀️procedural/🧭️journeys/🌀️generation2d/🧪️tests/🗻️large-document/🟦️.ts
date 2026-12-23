/** 🧭️ The `large-document` journey of generation2d: double the Demo three times to 32 widgets, then add a generation and edit its width, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { graphVerifiersV1 } from "../🕸️graph/🟦️.ts";

const verifiers = graphVerifiersV1();
await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "large-document", test, verifiers);
