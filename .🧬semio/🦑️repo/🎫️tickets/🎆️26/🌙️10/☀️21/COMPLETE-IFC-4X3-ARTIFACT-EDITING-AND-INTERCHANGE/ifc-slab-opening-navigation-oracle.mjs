import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const here=new URL("./",import.meta.url),patch=JSON.parse(await readFile(new URL("ifc-slab-opening-navigation-patch.json",here),"utf8"));
for(const [kind,file] of [["app","🗑️generated/ifc-slab-details-source/0.proposed"],["html","🗑️generated/ifc-slab-details-source/7.proposed"]]){
 let source=await readFile(new URL(file,here),"utf8");
 for(const [before,after] of patch[kind]){assert.equal(source.split(before).length,2,kind+" anchor");source=source.replace(before,after);}
 assert(source.includes(kind==="app"?"function navigateSlabEntity":"id=\"slab-opening-navigation\""));
}
const text=await readFile(new URL("official-slab-openings.ifc",here),"utf8"),pairs=[];
for(const match of text.matchAll(/#\d+\s*=\s*IFCRELVOIDSELEMENT\([^\n]*?,#(\d+),#(\d+)\);/g))pairs.push([match[1],match[2]]);
assert.deepEqual(pairs.filter(([host])=>host==="303").map(([,opening])=>opening),["325","336"]);
const unique=new Map();for(const [host,opening] of [...pairs,["999","325"]])unique.set(opening,unique.has(opening)?null:host);
assert.equal(unique.get("325"),null);assert.equal(unique.get("336"),"303");
const page=Array.from({length:65},(_,i)=>String(i)).slice(32,64);assert.equal(page.length,32);assert.equal(page[0],"32");assert.equal(page.at(-1),"63");
const clamp=(offset,count)=>Math.min(offset,Math.max(0,Math.ceil(count/32)-1)*32);
assert.equal(clamp(64,2),0);assert.equal(clamp(64,33),32);assert.equal(clamp(32,0),0);
const body=patch.app.find(([,after])=>after.includes("function showSlabNavigation"))[1];
assert(body.includes("slabNavigationPrevious.disabled ? slabNavigationTitle : slabNavigationPrevious"));
assert(body.includes("slabNavigationNext.disabled ? slabNavigationTitle : slabNavigationNext"));
assert(patch.app.some(([,after])=>after.includes('ifcCheckpoint(control, "prototype-openings"')));
console.log("navigation patch anchors, official relationships, ambiguity and pagination oracle passed; browser not executed");
