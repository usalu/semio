/** 🦊 Mounts I-section material details in the isolated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const materialProfile=await followup("--material-profile",async controls=>(await import("./ifc-firefox-i-profile-material.mjs")).checkIProfileMaterial(controls));\n  console.log(JSON.stringify({materialProfile}));\n';
plugin({name:"material-profile-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}));}});
process.argv.push("--material-profile");
await import(pathToFileURL(file).href);
