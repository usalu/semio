/** 🧪 Run the authored HVAC seam case with the existing isolated Firefox driver. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";
const file = resolve(import.meta.dirname, "ifc-firefox-bidi-smoke.mjs");
const original = readFileSync(file, "utf8");
const anchor = '  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if (original.split(anchor).length !== 2) throw Error("Firefox driver anchor");
const insert = '  const hvacSeam=await followup("--hvac-seam",async controls=>(await import("./ifc-firefox-road-seam.mjs")).checkRoadSeam(controls,"hvac"));\n  console.log(JSON.stringify({hvacSeam}));\n';
plugin({ name: "hvac-seam-firefox-driver", setup(builder) { builder.onLoad({ filter: /ifc-firefox-bidi-smoke[.]mjs$/u }, () => ({ contents: original.replace(anchor, insert + anchor), loader: "js", resolveDir: dirname(file) })); } });
process.argv.push("--hvac-seam");
await import(pathToFileURL(file).href);
