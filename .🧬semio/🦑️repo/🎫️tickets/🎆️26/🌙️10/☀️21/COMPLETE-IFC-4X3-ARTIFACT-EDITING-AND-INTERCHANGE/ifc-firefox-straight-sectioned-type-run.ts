/** 🧪 Add one ticket-local case to the existing isolated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const straightSectionedType=await followup("--straight-sectioned-type",async controls=>(await import("./ifc-firefox-straight-sectioned-type.mjs")).checkStraightSectionedType(controls));\n  console.log(JSON.stringify({straightSectionedType}));\n';
const content=original.replace(anchor,insert+anchor);process.argv.push("--straight-sectioned-type");plugin({name:"straight-sectioned-type-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:content,loader:"js",resolveDir:dirname(file)}))}});await import(pathToFileURL(file).href);
