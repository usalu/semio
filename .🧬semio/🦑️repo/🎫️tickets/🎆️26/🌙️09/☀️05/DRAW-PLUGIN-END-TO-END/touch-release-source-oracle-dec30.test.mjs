import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const sourceUrl = new URL("../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx",import.meta.url);
const fixtureUrl = new URL("../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🧪️tests/touch-release-travel.json",import.meta.url);
const schemaUrl = new URL("../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🧪️tests/touch-release-travel.schema.json",import.meta.url);
const source = await readFile(sourceUrl,"utf8"), fixture=JSON.parse(await readFile(fixtureUrl,"utf8")), schema=JSON.parse(await readFile(schemaUrl,"utf8"));
function section(start,end){const first=source.indexOf(start),last=source.indexOf(end,first+start.length);assert(first>=0&&last>first);return source.slice(first,last);}
const slop=Number(source.match(/export const CANVAS_TOUCH_SLOP_PX = (\d+);/)?.[1]);
const tap=source.match(/export const CANVAS_DOUBLE_TAP = \{ windowMs: (\d+), slopPx: (\d+) \}/);assert(tap);const doubleTap={windowMs:Number(tap[1]),slopPx:Number(tap[2])};
const heldSource=section("const pressHeld = () => {","const onContextMenu ="), upSource=section("const onPointerUp = (ev: PointerEvent) => {","const onPointerCancel =").replace("(ev: PointerEvent)","(ev)");
const create = new Function("CANVAS_TOUCH_SLOP_PX","CANVAS_DOUBLE_TAP",`
 let pressed=null, held=null, tap=null, aborted=null, swallowed=false;const calls=[], tapPoints=[];
 const canvas={hasPointerCapture:()=>false,releasePointerCapture(){},getBoundingClientRect:()=>({left:0,top:0})};
 const palm={read:()=>"accept"}, gestures={up:()=>({kind:"single"})}, scheduler={paintNow(){}};
 const pointerStartRef={current:()=>{}},touchTapRef={current:(x,y)=>tapPoints.push([x,y])}, syncPhysicalContact=()=>{},modifiersOf=()=>({});
 const session={pointerDown:()=>calls.push("down"),pointerMove:()=>calls.push("move"),pointerUp:()=>calls.push("up"),doubleClick:()=>calls.push("double")};
 ${heldSource}
 ${upSource}
 return {calls,tapPoints,down(id,point){pressed=id;held={x:point[0],y:point[1],extend:false,modifiers:{},pointerId:id}},up(id,point,time){onPointerUp({pointerId:id,pointerType:"touch",clientX:point[0],clientY:point[1],timeStamp:time})},tap:()=>tap};
`);
test("release-only travel forwards the move and clears double-tap history",()=>{
 assert.equal(new Ajv().validate(schema,fixture),true);const state=create(slop,doubleTap);
 state.down(1,fixture.first);state.up(1,fixture.first,100);
 state.down(2,fixture.start);state.up(2,fixture.end,150);
 assert.equal(state.tap(),null);
 state.down(3,fixture.end);state.up(3,fixture.end,200);
 assert.equal(state.calls.filter(value=>value==="double").length,0);
 state.down(4,fixture.end);state.up(4,fixture.end,250);
 assert.deepEqual(state.tapPoints,[fixture.first,fixture.end,fixture.end]);
 assert.deepEqual(state.calls,["down","up","down","move","up","down","up","down","up","double"]);
});
test("the slop boundary promotes only a travelled release",()=>{
 for(const [distance,moves] of [[slop-0.01,0],[slop,1],[slop+1,1]]){
  const state=create(slop,doubleTap);state.down(1,[0,0]);state.up(1,[distance,0],100);
  assert.equal(state.calls.filter(value=>value==="move").length,moves);assert.equal(Boolean(state.tap()),moves===0);
 }
});
