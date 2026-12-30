/** 🧪 Add one ticket-local case to the existing isolated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const ifc4Volume=await followup("--ifc4-volume",async controls=>(await import("./ifc-firefox-ifc4-volume-edit.mjs")).checkIfc4VolumeEdit(controls));\n  console.log(JSON.stringify({ifc4Volume}));\n';
const content=original.replace(anchor,insert+anchor);process.argv.push("--ifc4-volume");plugin({name:"ifc4-volume-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:content,loader:"js",resolveDir:dirname(file)}))}});await import(pathToFileURL(file).href);
