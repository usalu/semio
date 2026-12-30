/** 🧪 Run the fixed-reference station case with the existing isolated Firefox driver. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";
const file = resolve(import.meta.dirname, "ifc-firefox-bidi-smoke.mjs");
const original = readFileSync(file, "utf8");
const anchor = '  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if (original.split(anchor).length !== 2) throw Error("Firefox driver anchor");
const insert = '  const fixedStation=await followup("--fixed-station",async controls=>(await import("./ifc-firefox-gradient-station.mjs")).checkGradientStation(controls,(await import("./ifc-fixed-station-cases.json")).default,(source,{before,after})=>source.replace(`IFCLENGTHMEASURE(${before[0]}.), IFCLENGTHMEASURE(${before[1]}.), #121`,`IFCLENGTHMEASURE(${after[0]}.), IFCLENGTHMEASURE(${after[1]}.), #121`)));\n  console.log(JSON.stringify({fixedStation}));\n';
plugin({ name: "fixed-station-firefox-driver", setup(builder) { builder.onLoad({ filter: /ifc-firefox-bidi-smoke[.]mjs$/u }, () => ({ contents: original.replace(anchor, insert + anchor), loader: "js", resolveDir: dirname(file) })); } });
process.argv.push("--fixed-station");
await import(pathToFileURL(file).href);
