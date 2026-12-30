/** 🦊 Run IFC4 type material in the isolated stock Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");const insert='  const typeMaterial=await followup("--type-material-ifc4",async controls=>(await import("./ifc-firefox-type-material.mjs")).checkTypeMaterial(controls));\n  console.log(JSON.stringify({typeMaterial}));\n';plugin({name:"type-material-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}))}});process.argv.push("--type-material-ifc4");await import(pathToFileURL(file).href);
