/** 📐 The Semio idiom audit of the dev page: the acceptance test's own browser runner (`🧪️tests/🧬️idiom/🏃️run.mjs`), one JSON line per screen and one per introduction step. Usage: node idiom-audit.mjs <vp,vp> [scheme] — env SCREENS ("" is the overview), IDIOM_BASE; exit code 1 on any violation unless IDIOM_REPORT=1. */
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
const root = join(dirname(fileURLToPath(import.meta.url)), "../../../../../../../..");
const run = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs")).href);
const [vpArg = "375x812,1440x900", scheme = "light"] = process.argv.slice(2);
if (process.env.SCREENS !== undefined) process.env.IDIOM_SCREENS = process.env.SCREENS;
const browser = await run.launch();
let bad = 0;
for (const vp of vpArg.split(",").map((name) => run.geometry.viewports.find((one) => one.name === name)).filter(Boolean)) {
  for (const entry of await run.measure(browser, vp, scheme)) {
    bad += run.counts(entry) === "" ? 0 : 1;
    console.log(JSON.stringify({ ...entry, summary: run.counts(entry) }));
  }
  for (const step of await run.introduction(browser, vp, scheme)) {
    bad += step.overlap > 0 ? 1 : 0;
    console.log(JSON.stringify({ intro: true, ...step }));
  }
}
await browser.close();
process.exitCode = bad > 0 && !process.env.IDIOM_REPORT ? 1 : 0;
