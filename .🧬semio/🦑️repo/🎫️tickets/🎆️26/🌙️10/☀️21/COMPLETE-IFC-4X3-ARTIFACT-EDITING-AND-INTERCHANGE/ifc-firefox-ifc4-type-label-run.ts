/** 🧪 Add an authentic IFC4 type-label case to the isolated Firefox driver. */
import {readFileSync} from "node:fs";import {dirname,resolve} from "node:path";import {pathToFileURL} from "node:url";import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const typeLabel=await followup("--ifc4-type-label",async controls=>(await import("./ifc-firefox-ifc4-type-label.mjs")).checkTypeLabel(controls));\n  console.log(JSON.stringify({typeLabel}));\n';
plugin({name:"ifc4-type-label-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}))}});process.argv.push("--ifc4-type-label");await import(pathToFileURL(file).href);
