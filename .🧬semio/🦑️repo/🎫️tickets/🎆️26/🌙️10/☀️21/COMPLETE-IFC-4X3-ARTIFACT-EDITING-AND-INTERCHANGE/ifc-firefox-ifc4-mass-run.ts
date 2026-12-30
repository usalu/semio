/** 🧪 Add the synthetic mass case to the existing isolated Firefox driver. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";
const file = resolve(import.meta.dirname, "ifc-firefox-bidi-smoke.mjs"), original = readFileSync(file, "utf8");
const anchor = '  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if (original.split(anchor).length !== 2) throw Error("Firefox driver anchor");
const insert = '  const ifc4Mass=await followup("--ifc4-mass",async controls=>(await import("./ifc-firefox-ifc4-mass.mjs")).checkIfc4Mass(controls));\n  console.log(JSON.stringify({ifc4Mass}));\n';
plugin({ name: "ifc4-mass-firefox-driver", setup(builder) { builder.onLoad({ filter: /ifc-firefox-bidi-smoke[.]mjs$/u }, () => ({ contents: original.replace(anchor, insert + anchor), loader: "js", resolveDir: dirname(file) })); } });
process.argv.push("--ifc4-mass"); await import(pathToFileURL(file).href);
