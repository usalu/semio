/** 🧪 Add a private last-body grid case to the authenticated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const gridLastBody=await followup("--grid-last-body",async controls=>(await import("./ifc-firefox-grid-last-body.mjs")).checkGridLastBody(controls));\n  console.log(JSON.stringify({gridLastBody}));\n';
const content=original.replace(anchor,insert+anchor);process.argv.push("--grid-last-body");plugin({name:"grid-last-body-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:content,loader:"js",resolveDir:dirname(file)}))}});await import(pathToFileURL(file).href);
