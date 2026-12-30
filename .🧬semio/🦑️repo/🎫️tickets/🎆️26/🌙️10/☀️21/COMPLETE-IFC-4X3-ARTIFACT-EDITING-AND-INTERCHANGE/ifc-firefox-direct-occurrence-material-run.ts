/** 🦊 Run IFC4 direct occurrence material in isolated Firefox. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");const insert='  const directOccurrence=await followup("--direct-occurrence-ifc4",async controls=>(await import("./ifc-firefox-direct-occurrence-material.mjs")).checkDirectOccurrence(controls));\n  console.log(JSON.stringify({directOccurrence}));\n';plugin({name:"direct-occurrence-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}))}});process.argv.push("--direct-occurrence-ifc4");await import(pathToFileURL(file).href);
