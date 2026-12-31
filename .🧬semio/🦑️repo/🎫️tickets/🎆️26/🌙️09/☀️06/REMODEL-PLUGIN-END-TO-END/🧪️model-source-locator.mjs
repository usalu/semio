import _ from "lodash";
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
const {cases}=JSON.parse(await readFile(new URL("./🔣️model-source-locator.json",import.meta.url),"utf8"));
for(const c of cases){const streams=_.filter(c.streams,{id:c.stream});const frames=streams.length===1?_.filter(streams[0].frames,{index:c.frame}):[];assert.equal(frames.length===1?frames[0].asset:null,c.expected,c.id);}
console.log("Model source uniqueness oracle passed.");
