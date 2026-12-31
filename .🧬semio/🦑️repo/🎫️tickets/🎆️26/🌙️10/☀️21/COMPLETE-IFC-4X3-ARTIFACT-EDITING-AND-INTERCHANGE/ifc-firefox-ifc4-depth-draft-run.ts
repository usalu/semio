/** 🧰 Attaches the depth draft proof to the independently pinned Firefox harness. */
import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),source=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
const extra='  const depthDraft=await followup("--depth-draft",async controls=>(await import("./ifc-firefox-ifc4-depth-draft.mjs")).checkDepthDraft(controls));\n  console.log(JSON.stringify({depthDraft}));\n';
if(source.split(anchor).length!==2)throw Error("Firefox driver anchor");
plugin({name:"depth-draft-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:source.replace(anchor,extra+anchor),loader:"js",resolveDir:dirname(file)}));}});
process.argv.push("--depth-draft");
await import(pathToFileURL(file).href);
