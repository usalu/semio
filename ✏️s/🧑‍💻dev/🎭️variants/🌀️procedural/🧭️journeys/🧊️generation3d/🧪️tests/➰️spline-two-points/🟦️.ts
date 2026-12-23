/** 🧭️ The `spline-two-points` journey of generation3d, in English and German, on this agent's serve instance.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";

import { workflowVerifiersV1 } from "../🎬️workflows/🟦️.ts";

const verifiers = { verify: workflowVerifiersV1 };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json", "spline-two-points", test, verifiers);
