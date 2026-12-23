/** 🧭️ The `catalogue-measure` journey of generation3d solid modelling, in English and German, on this agent's serve instance.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { solidVerifiersV1 } from "../🎬️solids/🟦️.ts";

const verifiers = { verify: solidVerifiersV1 };

await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧱️solids/🔣️.json", "catalogue-measure", test, verifiers);
