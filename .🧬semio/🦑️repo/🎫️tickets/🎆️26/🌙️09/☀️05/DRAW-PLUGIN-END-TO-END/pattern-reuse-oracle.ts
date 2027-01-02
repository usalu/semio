import { createCanvas, loadImage, Path2D, DOMMatrix } from "@napi-rs/canvas";
import { strict as assert } from "node:assert";
const root = new Bun.Glob("🧰️framework/🛍️products/💻️os/🔨️modules/**/📐️Canvas2dHost/🎨️paint/🟦️.ts").scanSync(".").next().value!;
const fixture = new Bun.Glob("🧰️framework/🛍️products/💻️os/🔨️modules/**/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎨️paint/pattern-reuse.json").scanSync(".").next().value!;
const { drawSceneNode } = await import(`${process.cwd()}/${root}`);
const law = await Bun.file(fixture).json();
Object.assign(globalThis, {Path2D, DOMMatrix});
const source = createCanvas(...law.tileSize), sourceCtx=source.getContext("2d");
law.tileColors.forEach((color: string,i:number)=>{sourceCtx.fillStyle=color;sourceCtx.fillRect(i,0,1,1)});
const image=await loadImage(source.toBuffer("image/png"));
const otherSource=createCanvas(...law.tileSize),otherCtx=otherSource.getContext("2d");otherCtx.fillStyle="#00dd00";otherCtx.fillRect(0,0,...law.tileSize);
const other=await loadImage(otherSource.toBuffer("image/png"));
for(const row of law.cases) {
 const actual=createCanvas(...law.size), ctx=actual.getContext("2d"), original=ctx.createPattern.bind(ctx);let count=0;
 ctx.createPattern=(...args:Parameters<typeof original>)=>{count++;return original(...args)};
 const pattern=(matrix:number[])=>({kind:"pattern",asset:"tile",width:2,height:1,transform:matrix});
 const layer={segments:law.segments,fill:pattern(row.fill),stroke:{width:2,paint:{...pattern(row.stroke),asset:row.strokeAsset ?? "tile"}}};
 const images=new Map([["source",image],["second",other]]), sources=new Map([["tile","source"],["other","second"]]);
 for(let frame=0;frame<3;frame++) drawSceneNode(ctx,layer,images,1,sources);
 assert.equal(count,row.patterns*3,`${row.name}: pattern construction count`);
 const expected=createCanvas(...law.size), ref=expected.getContext("2d");
 const path=new Path2D("M1 1L11 1L11 7L1 7Z");ref.imageSmoothingEnabled=false;
 for(let frame=0;frame<3;frame++) {const fill=ref.createPattern(image,"repeat")!,stroke=ref.createPattern(row.strokeAsset ? other : image,"repeat")!;fill.setTransform(new DOMMatrix(row.fill));stroke.setTransform(new DOMMatrix(row.stroke));ref.fillStyle=fill;ref.strokeStyle=stroke;ref.lineWidth=2;ref.fill(path,"evenodd");ref.stroke(path)}
 assert.deepEqual(ctx.getImageData(0,0,...law.size).data,ref.getImageData(0,0,...law.size).data,`${row.name}: independent Canvas pixels`);
 console.log(`${row.name}: ${count} pattern constructions, pixels match`);
}
