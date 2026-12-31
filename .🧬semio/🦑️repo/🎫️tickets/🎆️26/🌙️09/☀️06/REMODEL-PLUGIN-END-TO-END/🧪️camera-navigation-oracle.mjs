import _ from "lodash";
import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
const file="✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚧️retained-commands/🧫️camera-navigation.json";
const f=JSON.parse(await readFile(file,"utf8"));
const valid=_.sortBy(f.poses,[p=>p.frame===null?1:0,p=>p.frame??0,"id"]);
for(const c of f.cases){const index=valid.findIndex(p=>p.id===c.selected);const next=index<0?(c.forward?0:valid.length-1):(index+(c.forward?1:valid.length-1))%valid.length;const chosen=valid[next]; assert.equal(chosen?.id??null,c.expected,JSON.stringify(c)); const frame=_.find(f.frames,{index:chosen.frame,asset:chosen.asset}); assert.equal(frame?f.stream:c.priorStream,c.expectedStream); assert.equal(frame?.index??c.priorFrame,c.expectedFrame);}
for(const c of f.resolutions){const pose=c.selected===null?_.find(f.poses,p=>p.frame===c.priorFrame && _.some(f.frames,{index:p.frame,asset:p.asset}) && c.priorStream===f.stream):_.find(f.poses,{id:c.selected});assert.equal(pose?.id??null,c.expected,JSON.stringify(c));}
console.log("Camera navigation agrees with Lodash.");
