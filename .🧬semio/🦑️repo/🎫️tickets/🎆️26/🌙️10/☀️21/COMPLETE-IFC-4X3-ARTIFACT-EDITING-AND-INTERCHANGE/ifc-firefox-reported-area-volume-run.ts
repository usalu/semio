/** 🧪 Run the original IFC2X3 area and volume case with the existing isolated Firefox driver. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";
const file = resolve(import.meta.dirname, "ifc-firefox-bidi-smoke.mjs");
const original = readFileSync(file, "utf8");
const anchor = '  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if (original.split(anchor).length !== 2) throw Error("Firefox driver anchor");
const insert = '  const reportedAreaVolume=await followup("--reported-area-volume",async controls=>(await import("./ifc-firefox-reported-area-volume.mjs")).checkReportedAreaVolume(controls));\n  console.log(JSON.stringify({reportedAreaVolume}));\n';
plugin({ name: "reported-area-volume-firefox-driver", setup(builder) { builder.onLoad({ filter: /ifc-firefox-bidi-smoke[.]mjs$/u }, () => ({ contents: original.replace(anchor, insert + anchor), loader: "js", resolveDir: dirname(file) })); } });
process.argv.push("--reported-area-volume");
await import(pathToFileURL(file).href);
