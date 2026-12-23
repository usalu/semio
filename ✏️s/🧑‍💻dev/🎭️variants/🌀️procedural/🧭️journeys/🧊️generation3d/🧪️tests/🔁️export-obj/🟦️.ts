/** 🧭️ The `export-obj` journey of generation3d, in English and German, on this agent's serve instance.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { verifyBoxFilletObjV1 } from "../📤️export/📐️obj.ts";

const verifiers = { verifyDownload: verifyBoxFilletObjV1 };
await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json", "export-obj", test, verifiers);
