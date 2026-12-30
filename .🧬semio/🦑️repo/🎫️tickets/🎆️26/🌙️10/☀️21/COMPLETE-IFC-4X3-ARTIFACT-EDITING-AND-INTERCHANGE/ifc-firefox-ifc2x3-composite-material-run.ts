import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {plugin} from 'bun';
const file=resolve(import.meta.dirname,'ifc-firefox-bidi-smoke.mjs'),original=readFileSync(file,'utf8'),anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';if(original.split(anchor).length!==2)throw Error('Firefox driver anchor');const insert='  const materialReplace2=await followup("--material-replace-2",async controls=>(await import("./ifc-firefox-ifc2x3-composite-material.mjs")).checkMaterialReplace2(controls));\n  console.log(JSON.stringify({materialReplace2}));\n';plugin({name:'material-replace-2-firefox',setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:original.replace(anchor,insert+anchor),loader:'js',resolveDir:dirname(file)}))}});process.argv.push('--material-replace-2');await import(pathToFileURL(file).href);
