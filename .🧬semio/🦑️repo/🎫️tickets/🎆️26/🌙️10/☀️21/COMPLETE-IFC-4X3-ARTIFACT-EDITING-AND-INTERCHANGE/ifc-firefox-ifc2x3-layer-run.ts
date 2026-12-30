/** 🦊 Mounts the retained IFC2X3 material layer proof in the stock Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const ifc2x3Layer=await followup("--ifc2x3-layer",async controls=>(await import("./ifc-firefox-ifc2x3-layer.mjs")).checkIfc2x3Layer(controls));\n  console.log(JSON.stringify({ifc2x3Layer}));\n';
plugin({name:"ifc2x3-layer-firefox",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}));}});
process.argv.push("--ifc2x3-layer");
await import(pathToFileURL(file).href);
