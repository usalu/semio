/** 🧪 Runs the indexed section case through the authenticated Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
if(original.split(anchor).length!==2)throw Error("Firefox driver anchor");
const insert='  const indexedSectioned=await followup("--indexed-section",async controls=>(await import("./ifc-firefox-sectioned-directrix.mjs")).checkIndexedSectioned(controls));\n  console.log(JSON.stringify({indexedSectioned}));\n';
const contents=original.replace(anchor,insert+anchor);
process.argv.push("--indexed-section");
plugin({name:"indexed-section-firefox-driver",setup(builder){
  builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents,loader:"js",resolveDir:dirname(file)}));
}});
await import(pathToFileURL(file).href);
