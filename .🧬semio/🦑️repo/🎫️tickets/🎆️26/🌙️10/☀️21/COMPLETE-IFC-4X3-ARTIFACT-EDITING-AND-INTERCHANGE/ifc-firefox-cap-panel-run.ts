/** 🦊 Mounts the selected-face probe in the stock Firefox test driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8");
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const capPanel=await followup("--cap-panel",async controls=>(await import("./ifc-firefox-cap-panel.mjs")).checkCapPanel(controls));\n  console.log(JSON.stringify({capPanel}));\n';
plugin({name:"cap-panel-firefox",setup(builder){
 builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:"js",resolveDir:dirname(file)}));
}});
process.argv.push("--cap-panel");
await import(pathToFileURL(file).href);
