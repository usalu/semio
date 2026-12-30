import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import assert from "node:assert/strict";
const load=createRequire(process.cwd()+"/package.json"),sharp=load("sharp");
const fixture=JSON.parse(await readFile("🧰️framework/🔨️modules/🗜️deflate/🛫️encode/⏳️cursor/🧪️tests/🧫️fixtures/png-filtered.json","utf8"));
const root=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/retained-deflate-png";
for(const row of fixture.vectors) for(const suffix of [".png","-hunk.png"]){const {data,info}=await sharp(root+"/"+row.id+suffix).ensureAlpha().raw().toBuffer({resolveWithObject:true});assert.equal(info.width,row.width);assert.equal(info.height,row.height);assert.deepEqual([...data],row.rgba);}
console.log("sharp decoded every independent and actual-hunk PNG pixel");
