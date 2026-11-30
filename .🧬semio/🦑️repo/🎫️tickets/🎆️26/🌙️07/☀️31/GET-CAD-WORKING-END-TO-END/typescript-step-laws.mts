import { stepBrowserLaws } from "../../../../../../../✏️s/🧑‍💻dev/📐️cad/🧪️tests/📐️step-session/🟦️.ts";

const start = performance.now();
await stepBrowserLaws();
console.log("stepBrowserLaws passed in", Math.round(performance.now() - start), "ms");
