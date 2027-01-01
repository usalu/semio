/** 🦊 Extends the exact stock Firefox explicit-port owner with the signed mapped case. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {plugin} from "bun";
const owner=resolve(import.meta.dirname,"ifc-firefox-r359-explicit-port.ts");
const source=await readFile(owner,"utf8");
const anchor='  ["--r359-inch-keyboard",';
assert.equal(source.split(anchor).length,2);
const overlay=source.replace(anchor,'  ["--signed-mapped", "ifc-firefox-signed-mapped.mjs", "checkSignedMapped", "signedMapped"],\n'+anchor);
plugin({name:"signed-mapped-stock-owner",setup(builder){
 builder.onLoad({filter:/ifc-firefox-r359-explicit-port[.]ts$/u},()=>({contents:overlay,loader:"ts",resolveDir:import.meta.dirname}));
}});
process.argv.push("--signed-mapped");
await import(pathToFileURL(owner).href);
