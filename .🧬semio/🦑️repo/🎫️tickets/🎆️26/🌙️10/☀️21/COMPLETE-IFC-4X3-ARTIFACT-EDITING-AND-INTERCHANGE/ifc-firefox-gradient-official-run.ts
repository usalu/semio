/** 🧪 Add one ticket-local case to the existing isolated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const gradientOfficial=await followup("--gradient-official",async controls=>(await import("./ifc-firefox-gradient-official.mjs")).checkGradientOfficial(controls));\n  console.log(JSON.stringify({gradientOfficial}));\n';
const content=original.replace(anchor,insert+anchor);process.argv.push("--gradient-official");plugin({name:"gradient-official-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:content,loader:"js",resolveDir:dirname(file)}))}});await import(pathToFileURL(file).href);
