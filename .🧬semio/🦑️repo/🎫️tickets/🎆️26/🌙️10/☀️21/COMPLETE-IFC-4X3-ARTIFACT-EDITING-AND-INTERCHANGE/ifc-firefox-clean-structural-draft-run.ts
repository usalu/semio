/** 🦊 Mounts the unedited Structural draft proof in the stock Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const cleanStructuralDraft=await followup("--clean-structural-draft",async controls=>(await import("./ifc-firefox-clean-structural-draft.mjs")).checkCleanStructuralDraft(controls));\n  console.log(JSON.stringify({cleanStructuralDraft}));\n';
plugin({name:"clean-structural-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}));}});
process.argv.push("--clean-structural-draft");
await import(pathToFileURL(file).href);
