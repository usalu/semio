import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const f=JSON.parse(await readFile(new URL("./mixed-opening.fixture.json",import.meta.url),"utf8"));
const place=(row,index,count)=>{
 const width=row.area/row.height, center=4*(index+0.5)/count;
 return [[center-width/2,0,row.sill],[center+width/2,0,row.sill],[center+width/2,0,row.sill+row.height],[center-width/2,0,row.sill+row.height]];
};
assert.deepEqual(place(f.windows[0],0,2),f.expected[0].polygon);
assert.deepEqual(place(f.doors[0],1,2),f.expected[1].polygon);
assert.deepEqual(place(f.windows[0],0,1),f.windowOnly);
const range=poly=>[Math.min(...poly.map(p=>p[0])),Math.max(...poly.map(p=>p[0])),Math.min(...poly.map(p=>p[2])),Math.max(...poly.map(p=>p[2]))];
const overlaps=(a,b)=>a[0]<b[1]&&b[0]<a[1]&&a[2]<b[3]&&b[2]<a[3];
assert.equal(overlaps(range(f.expected[0].polygon),range(f.expected[1].polygon)),false);
assert.equal(overlaps(range(f.expected[0].polygon),range(f.overlapDoor)),true);
