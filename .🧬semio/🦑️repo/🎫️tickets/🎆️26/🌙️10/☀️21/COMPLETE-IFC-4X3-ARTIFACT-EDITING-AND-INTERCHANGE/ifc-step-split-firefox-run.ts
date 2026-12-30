/** 🌐 Authenticated nine-asset split probe in the existing Firefox driver. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const file=resolve(import.meta.dirname,"ifc-firefox-bidi-smoke.mjs"),original=readFileSync(file,"utf8"),anchor="assert.equal(manifest.files.length,8);";
if(original.split(anchor).length!==2)throw Error("Firefox inventory anchor");
const content=original.replace(anchor,"assert.equal(manifest.files.length,9);");
plugin({name:"split-firefox-driver",setup(builder){builder.onLoad({filter:/ifc-firefox-bidi-smoke[.]mjs$/u},()=>({contents:content,loader:"js",resolveDir:dirname(file)}))}});
await import(pathToFileURL(file).href);
