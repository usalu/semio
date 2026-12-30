/** 🦊 Run the IFC2X3 direct material case with the existing isolated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");const insert='  const directMaterial=await followup("--direct-material-ifc2x3",async controls=>(await import("./ifc-firefox-direct-material.mjs")).checkDirectMaterial(controls));\n  console.log(JSON.stringify({directMaterial}));\n';plugin({name:"direct-material-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}))}});process.argv.push("--direct-material-ifc2x3");await import(pathToFileURL(file).href);
