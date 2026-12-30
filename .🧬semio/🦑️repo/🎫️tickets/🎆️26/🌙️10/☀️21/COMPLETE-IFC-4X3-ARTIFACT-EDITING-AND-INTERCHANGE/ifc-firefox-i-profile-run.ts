/** 🦊 Run the I-profile witness in the isolated stock Firefox harness. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");const insert='  const iProfile=await followup("--i-profile",async controls=>(await import("./ifc-firefox-i-profile.mjs")).checkIProfile(controls));\n  console.log(JSON.stringify({iProfile}));\n';plugin({name:"i-profile-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}))}});process.argv.push("--i-profile");await import(pathToFileURL(file).href);
