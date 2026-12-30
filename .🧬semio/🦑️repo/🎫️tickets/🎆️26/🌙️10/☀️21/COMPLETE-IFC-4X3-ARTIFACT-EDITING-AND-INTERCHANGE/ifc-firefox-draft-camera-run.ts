/** 🦊 Mounts the local camera proof in the isolated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const draftCamera=await followup("--draft-camera",async controls=>(await import("./ifc-firefox-draft-camera.mjs")).checkDraftCamera(controls));\n  console.log(JSON.stringify({draftCamera}));\n';
plugin({name:"draft-camera-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}));}});
process.argv.push("--draft-camera");
await import(pathToFileURL(file).href);
