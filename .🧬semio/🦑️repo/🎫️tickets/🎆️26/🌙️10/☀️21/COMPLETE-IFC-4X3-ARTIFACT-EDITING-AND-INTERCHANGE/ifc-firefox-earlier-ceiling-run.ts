/** 🧰 Mounts the earlier-ceiling probe in the authenticated stock Firefox harness. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const earlierCeilings=await followup("--earlier-ceilings",async controls=>(await import("./ifc-firefox-earlier-ceiling.mjs")).checkEarlierCeilings(controls));\n  console.log(JSON.stringify({earlierCeilings}));\n';
plugin({name:"earlier-ceiling-firefox",setup(builder){
  builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}));
}});
process.argv.push("--earlier-ceilings");
await import(pathToFileURL(file).href);
