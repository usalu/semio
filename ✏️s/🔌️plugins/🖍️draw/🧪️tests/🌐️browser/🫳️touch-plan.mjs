import assert from "node:assert/strict";

/** 🫳️ Makes bounded Chrome touch events from normalized canvas positions. */
export function touchPinchPlanV1(box, fixture) {
  const { x, y, width, height } = box;
  assert([x,y,width,height].every(Number.isFinite) && width > 0 && height > 0);
  assert(Number.isSafeInteger(fixture.steps) && fixture.steps > 0);
  const resolve = (point,id) => {
    assert(Array.isArray(point) && point.length === 2 && point.every(value => Number.isFinite(value) && value > 0 && value < 1));
    return { id, x: x + point[0] * width, y: y + point[1] * height };
  };
  const initial = fixture.initial.map((point,index) => resolve(point,index+1));
  const final = fixture.final.map((point,index) => resolve(point,index+1));
  assert.equal(initial.length, 2); assert.equal(final.length, 2);
  const moves = Array.from({length:fixture.steps},(_,index) => {
    const t=(index+1)/fixture.steps;
    return {type:"touchMove",touchPoints:initial.map((point,i)=>({id:point.id,x:point.x+(final[i].x-point.x)*t,y:point.y+(final[i].y-point.y)*t}))};
  });
  return [{type:"touchStart",touchPoints:[initial[0]]},{type:"touchStart",touchPoints:initial},...moves,{type:"touchEnd",touchPoints:[]}];
}

/** ✍️ Makes a single contact traverse an authored drag after all pinch contacts have ended. */
export function touchDragPlanV1(box, drag) {
  const {x,y,width,height}=box;
  assert([x,y,width,height].every(Number.isFinite) && width>0 && height>0);
  assert(Number.isSafeInteger(drag.steps) && drag.steps>0);
  const point=coordinates=>{
    assert(Array.isArray(coordinates) && coordinates.length===2 && coordinates.every(value=>Number.isFinite(value) && value>0 && value<1));
    return {id:3,x:x+coordinates[0]*width,y:y+coordinates[1]*height};
  };
  const first=point(drag.from),last=point(drag.to);
  assert(Math.hypot(last.x-first.x,last.y-first.y)>8,"Touch drag must cross the canvas touch slop");
  return [{type:"touchStart",touchPoints:[first]},...Array.from({length:drag.steps},(_,index)=>{
    const t=(index+1)/drag.steps;
    return {type:"touchMove",touchPoints:[{id:3,x:first.x+(last.x-first.x)*t,y:first.y+(last.y-first.y)*t}]};
  }),{type:"touchEnd",touchPoints:[]}];
}
