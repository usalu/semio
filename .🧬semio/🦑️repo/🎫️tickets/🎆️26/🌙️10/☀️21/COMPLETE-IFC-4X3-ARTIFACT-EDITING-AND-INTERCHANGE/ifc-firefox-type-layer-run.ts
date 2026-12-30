/** 🦊 Run an IFC4 type layer witness in isolated stock Firefox. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");const insert='  const typeLayer=await followup("--type-layer",async controls=>(await import("./ifc-firefox-type-layer.mjs")).checkTypeLayer(controls));\n  console.log(JSON.stringify({typeLayer}));\n';plugin({name:"type-layer-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}))}});process.argv.push("--type-layer");await import(pathToFileURL(file).href);
