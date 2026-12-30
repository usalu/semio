/** 🖱️ Tests wheel and pinch anchors against an independent affine projection. */
import { expect,test } from "bun:test";
import { JSDOM } from "jsdom";
import { Vector2 } from "three";
import { resolve } from "node:path";
import cases from "./ifc-focal-zoom-cases.json";
const { connectViewportInput } = await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/viewport-input.ts"));

const { left,top,border,width,height } = cases.viewport;
const center = new Vector2(left+border+width/2,top+border+height/2);
const scale = Math.min(width,height);

function mount() {
  const { window } = new JSDOM("<canvas></canvas>");
  const canvas = window.document.querySelector("canvas")!;
  Object.defineProperties(canvas,{
    clientWidth:{value:width},clientHeight:{value:height},
    clientLeft:{value:border},clientTop:{value:border},
    getBoundingClientRect:{value:()=>({left,top})},
    setPointerCapture:{value:()=>{}},
  });
  const camera = {...cases.camera};
  let draws = 0;
  connectViewportInput(canvas,camera,()=>{draws++;},()=>{},()=>{},()=>undefined);
  return { window, canvas, camera, draws:()=>draws };
}

function checkAnchor(camera: typeof cases.camera, from: Vector2, to: Vector2) {
  const world = from.clone().sub(center)
    .addScaledVector(new Vector2(cases.camera.panX,cases.camera.panY),-scale)
    .divideScalar(cases.camera.zoom);
  const position = world.multiplyScalar(camera.zoom)
    .addScaledVector(new Vector2(camera.panX,camera.panY),scale)
    .add(center);
  expect(position.x).toBeCloseTo(to.x,8);
  expect(position.y).toBeCloseTo(to.y,8);
}

for(const candidate of cases.wheels) test(candidate.name,()=>{
  const {window,canvas,camera,draws}=mount();
  try {
    const event=new window.WheelEvent("wheel",{cancelable:true,deltaMode:candidate.mode,deltaY:candidate.delta,clientX:candidate.x,clientY:candidate.y});
    canvas.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(camera.zoom).toBeCloseTo(Math.min(20,cases.camera.zoom*Math.exp(-candidate.pixels/1000)),8);
    const anchor=new Vector2(candidate.x,candidate.y);
    checkAnchor(camera,anchor,anchor);
    expect(draws()).toBe(1);
  } finally {window.close();}
});

test("pinch follows the moving two-finger midpoint with one redraw",()=>{
  const {window,canvas,camera,draws}=mount();
  const [first,second,move]=[cases.pinch.first,cases.pinch.second,cases.pinch.move].map(([x,y])=>new Vector2(x,y));
  try {
    const pointer=(type:string,pointerId:number,point:Vector2)=>{
      const event=new window.MouseEvent(type,{button:0,clientX:point.x,clientY:point.y});
      Object.defineProperties(event,{pointerType:{value:"touch"},pointerId:{value:pointerId}});
      const handler=type==="pointerdown"?canvas.onpointerdown:canvas.onpointermove;
      handler?.call(canvas,event as unknown as PointerEvent);
    };
    pointer("pointerdown",1,first!);
    pointer("pointerdown",2,second!);
    pointer("pointermove",2,move!);
    expect(camera.zoom).toBeCloseTo(cases.camera.zoom*first!.distanceTo(move!)/first!.distanceTo(second!),8);
    checkAnchor(camera,first!.clone().lerp(second!,.5),first!.clone().lerp(move!,.5));
    expect(draws()).toBe(1);
  } finally {window.close();}
});
