/** 🧭️ The `preview-paths-1` journey of generation2d: the preview of Polyline, Rect Path, Arc, Quadratic Curve, Cubic Curve, Spline, SVG Path, Start Path built from an empty document, in English and German.
 * @see ../../🔣️.json */
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { osDevJourneyTestsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { operatorVerifiersV1 } from "../🧮️operators/🟦️.ts";

const verifiers = operatorVerifiersV1();
await osDevJourneyTestsV1("✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json", "preview-paths-1", test, verifiers);
