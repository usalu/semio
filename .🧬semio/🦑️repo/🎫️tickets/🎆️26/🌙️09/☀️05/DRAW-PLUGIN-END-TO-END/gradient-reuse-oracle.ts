import { createCanvas, Path2D } from "@napi-rs/canvas";
import { strict as assert } from "node:assert";
const root = new Bun.Glob("🧰️framework/🛍️products/💻️os/🔨️modules/**/📐️Canvas2dHost/🎨️paint/🟦️.ts").scanSync(".").next().value!;
const fixture = new Bun.Glob("🧰️framework/🛍️products/💻️os/🔨️modules/**/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎨️paint/gradient-reuse.json").scanSync(".").next().value!;
const { drawSceneNode } = await import(`${process.cwd()}/${root}`);
const law = await Bun.file(fixture).json();
Object.assign(globalThis, {Path2D});
for(const row of law.cases) {
 const actual=createCanvas(...law.size), ctx=actual.getContext("2d"), original=ctx.createLinearGradient.bind(ctx);let count=0;
 ctx.createLinearGradient=(...args:Parameters<typeof original>)=>{count++;return original(...args)};
 const gradient=(x2:number,blue:number)=>({kind:"linearGradient",x1:0,y1:0,x2,y2:0,stops:[{offset:0,color:[1,0,0,1]},{offset:1,color:[0,0,blue,1]}]});
 const layer={segments:law.segments,fill:gradient(12,1),stroke:{width:2,paint:gradient(row.strokeX2,row.strokeBlue)}};
 drawSceneNode(ctx,layer,new Map());
 assert.equal(count,row.expected,`${row.name}: gradient construction count`);
 const expected=createCanvas(...law.size), ref=expected.getContext("2d"), path=new Path2D("M2 2L14 2L14 10L2 10Z");
 const fill=ref.createLinearGradient(0,0,12,0), stroke=ref.createLinearGradient(0,0,row.strokeX2,0);
 fill.addColorStop(0,"rgba(255,0,0,1)");fill.addColorStop(1,"rgba(0,0,255,1)");stroke.addColorStop(0,"rgba(255,0,0,1)");stroke.addColorStop(1,`rgba(0,0,${255*row.strokeBlue},1)`);
 ref.fillStyle=fill;ref.strokeStyle=stroke;ref.lineWidth=2;ref.fill(path,"evenodd");ref.stroke(path);
 assert.deepEqual(ctx.getImageData(0,0,...law.size).data,ref.getImageData(0,0,...law.size).data,`${row.name}: independent Canvas pixels`);
 console.log(`${row.name}: ${count} gradients, pixels match`);
}
