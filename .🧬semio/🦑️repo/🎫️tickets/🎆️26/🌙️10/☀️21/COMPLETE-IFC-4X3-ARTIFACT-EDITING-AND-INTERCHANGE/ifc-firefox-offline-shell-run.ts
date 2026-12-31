/** 🧰 Mounts the offline-shell proof in the authenticated stock Firefox harness. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs");
let source=readFileSync(file,"utf8");
const once=(anchor:string,replacement:string)=>{
  assert.equal(source.split(anchor).length,2,anchor);
  source=source.replace(anchor,replacement);
};
const server='const server=createServer((request,response)=>{';
once(server,'let cut=false,rejected=0;\n'+server+'response.setHeader("Cache-Control","no-store");if(cut){rejected++;response.writeHead(503);response.end("Unavailable");return;}');
const anchor='  await snapshot();\n  console.log(JSON.stringify({modalHistory';
const inserted='  const offlineShell=await followup("--offline-shell",async controls=>(await import("./ifc-firefox-offline-shell.mjs")).checkOfflineShell(controls,(restore=false)=>{if(restore){cut=false;return;}const before=rejected;cut=true;return()=>rejected>before;}));\n  console.log(JSON.stringify({offlineShell}));\n';
once(anchor,inserted+anchor);
plugin({name:"offline-shell-firefox",setup(builder){
  builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:source,loader:"js",resolveDir:dirname(file)}));
}});
process.argv.push("--offline-shell");
await import(pathToFileURL(file).href);
