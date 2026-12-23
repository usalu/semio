/** 🧭️ The `preview-export-operators-1` journey of generation2d: the preview of Rect, Export SVG, Export PDF built from an empty document, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { operatorVerifiersV1 } from "../🧮️operators/🟦️.ts";

const verifiers = operatorVerifiersV1();
await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "preview-export-operators-1", test, verifiers);
