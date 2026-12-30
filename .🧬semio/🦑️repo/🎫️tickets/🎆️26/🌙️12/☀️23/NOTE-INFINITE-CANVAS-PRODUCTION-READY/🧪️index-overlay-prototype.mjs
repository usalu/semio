import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import Ajv from "ajv";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost";
const load = name => import(pathToFileURL(resolve(root, name)).href);
const { buildInkSpatialIndex, queryInkSpatialIndex, findInkSpatialPointHits, findInkSpatialMarqueeHits } = await load("🗂️ink-spatial-index/🟦️.ts");
const { flattenInkItems, inkItemExtent, inkMarqueeIncludesBounds } = await load("📐️ink-geometry/🟦️.ts");
const { applyEventsLocal } = await load("🌳️ink-document-ops/🟦️.ts");
const fixture = JSON.parse(await readFile(new URL("🧫️index-overlay-cases.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("🧬️index-overlay-cases.schema.json", import.meta.url), "utf8"));
const validate = new Ajv().compile(schema); assert.ok(validate(fixture), JSON.stringify(validate.errors));
const item = (id,x,y,extra={}) => ({ id, kind: "text", x, y, width: 40, height: 40, rotation: 0, visible: true, locked: false, paragraphs: [], ...extra });
const nested = item("group",200,200,{kind:"group",width:120,height:120,children:[item("child1",210,210),item("child2",260,260)]});
const base = [item("a",10,10), item("b",30,30), nested, item("locked",500,20,{locked:true}), item("hidden",550,20,{visible:false}), item("large",12000,12000,{width:5000,height:5000})];
const byId = Object.fromEntries(base.map(x=>[x.id,x]));
const index = buildInkSpatialIndex(base);
const points = [[15,15],[35,35],[215,215],[275,275],[510,30],[555,30],[13000,13000],[999,999]];
const rects = [{x:0,y:0,width:100,height:100},{x:190,y:190,width:140,height:140},{x:490,y:0,width:130,height:100},{x:11900,y:11900,width:5500,height:5500},{x:-50,y:-50,width:30000,height:30000}];
const ids = items => items.map(x=>x.id);
function prototype(baseIndex, changes, nextBlocks) {
 const all = baseIndex.items; const positions = baseIndex.positions;
 if (positions.size !== all.length || changes.some(x=>x.operation!=="updateBlock" || !baseIndex.topLevelIds.has(x.blockId))) return {mode:"rebuild", full:buildInkSpatialIndex(nextBlocks)};
 const replacements = [];
 for (const change of changes) {
  const old = all[positions.get(change.blockId)]; const before = flattenInkItems([old]); const after = flattenInkItems([change.block]);
  if (before.length!==after.length || before.some((x,i)=>x.id!==after[i].id || x.kind!==after[i].kind) || change.blockId!==change.block.id) return {mode:"rebuild",full:buildInkSpatialIndex(nextBlocks)};
  replacements.push(change.block);
 }
 const replaced = new Set(replacements.flatMap(x=>flattenInkItems([x]).map(y=>y.id)));
 if (replaced.size !== replacements.reduce((n,x)=>n+flattenInkItems([x]).length,0)) return {mode:"rebuild",full:buildInkSpatialIndex(nextBlocks)};
 const overlay = buildInkSpatialIndex(replacements);
 const merge = (oldItems, newItems) => [...oldItems.filter(x=>!replaced.has(x.id)),...newItems].sort((a,b)=>positions.get(a.id)-positions.get(b.id));
 const query = rect => merge(queryInkSpatialIndex(baseIndex,rect).map(i=>baseIndex.items[i]),queryInkSpatialIndex(overlay,rect).map(i=>overlay.items[i]));
 const hits = (x,y) => merge(findInkSpatialPointHits(baseIndex,x,y).reverse(),findInkSpatialPointHits(overlay,x,y).reverse()).reverse();
 const marquee = (rect,contained) => query(rect).filter(x=>x.visible && !x.locked && baseIndex.topLevelIds.has(x.id) && inkMarqueeIncludesBounds((replaced.has(x.id)?overlay:baseIndex).extents[(replaced.has(x.id)?overlay:baseIndex).positions.get(x.id)],rect,contained));
 return {mode:"overlay", query,hits,marquee, size:overlay.items.length};
}
for (const row of fixture) {
 let changes=[];
 const update = b => ({operation:"updateBlock",blockId:b.id,block:b});
 if(row.change==="move") changes=[update({...byId.a,x:210,y:210})];
 if(row.change==="group") changes=[update({...nested,x:400,children:nested.children.map(x=>({...x,x:x.x+200}))})];
 if(row.change==="resize") changes=[update({...byId.a,width:500,height:300})];
 if(row.change==="overlap") changes=[update({...byId.a,x:30,y:30})];
 if(row.change==="locked") changes=[update({...byId.locked,x:20})];
 if(row.change==="large") changes=[update({...byId.large,x:0,y:0})];
 if(row.change==="add") changes=[{operation:"addBlock",block:item("new",0,0)}];
 if(row.change==="reorder") changes=[update({...nested,children:[...nested.children].reverse()})];
 const next = applyEventsLocal({id:"fixture",blocks:base},changes).blocks;
 const oracle = buildInkSpatialIndex(next); const got = prototype(index,changes,next); assert.equal(got.mode,row.mode,row.id);
 for (const rect of rects) {
  const expected=queryInkSpatialIndex(oracle,rect).map(i=>oracle.items[i]);
  const actual=got.mode==="rebuild"?queryInkSpatialIndex(got.full,rect).map(i=>got.full.items[i]):got.query(rect);
  assert.deepEqual(ids(actual),ids(expected),`${row.id} rectangle`);
  assert.deepEqual(actual.map(inkItemExtent),expected.map(inkItemExtent),`${row.id} extents`);
  const snap=x=>x.filter(v=>v.visible&&v.kind!=="stroke"&&v.id!=="a").map(v=>v.id);
  assert.deepEqual(snap(actual),snap(expected),`${row.id} snap`);
  for(const contained of [true,false]) {
   const exp=findInkSpatialMarqueeHits(oracle,rect,contained);
   const act=got.mode==="rebuild"?findInkSpatialMarqueeHits(got.full,rect,contained):got.marquee(rect,contained);
   assert.deepEqual(ids(act),ids(exp),`${row.id} marquee`);
  }
 }
 for(const [x,y] of points){const expected=findInkSpatialPointHits(oracle,x,y);const actual=got.mode==="rebuild"?findInkSpatialPointHits(got.full,x,y):got.hits(x,y);assert.deepEqual(ids(actual),ids(expected),`${row.id} point`);}
 console.log(`${row.id}: ${got.mode}${got.mode==="overlay"?` changed-index-items=${got.size}`:""}`);
}
const many = Array.from({length:5000},(_,i)=>item(`item-${i}`,(i%100)*100,Math.floor(i/100)*100));
const manyBase=buildInkSpatialIndex(many);
const change={operation:"updateBlock",blockId:many[0].id,block:{...many[0],x:1000}};
const next=applyEventsLocal({id:"many",blocks:many},[change]).blocks;
const full=buildInkSpatialIndex(next), small=prototype(manyBase,[change],next);
assert.equal(small.mode,"overlay"); assert.equal(small.size,1);
for(const rect of rects) assert.deepEqual(ids(small.query(rect)),ids(queryInkSpatialIndex(full,rect).map(i=>full.items[i])));
console.log(`5,000-item workload: full-index-items=${full.items.length}, changed-index-items=${small.size}`);
console.log(`${fixture.length} prototype cases matched the full existing index`);
