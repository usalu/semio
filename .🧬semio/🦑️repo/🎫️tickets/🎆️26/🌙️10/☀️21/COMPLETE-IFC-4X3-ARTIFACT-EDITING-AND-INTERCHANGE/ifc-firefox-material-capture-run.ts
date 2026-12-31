/** 🦊 Run IFC4 source-decimal custody through the isolated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");const insert='  const materialCapture=await followup("--material-capture",async controls=>(await import("./ifc-firefox-material-capture.mjs")).checkMaterialCapture(controls));\n  console.log(JSON.stringify({materialCapture}));\n';plugin({name:"material-capture-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}))}});process.argv.push("--material-capture");await import(pathToFileURL(file).href);
