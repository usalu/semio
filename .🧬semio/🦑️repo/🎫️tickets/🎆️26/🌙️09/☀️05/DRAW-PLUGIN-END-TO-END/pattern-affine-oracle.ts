import {createCanvas,loadImage,Path2D,DOMMatrix} from "@napi-rs/canvas";
import sharp from "sharp";
import {strict as assert} from "node:assert";
const root=new Bun.Glob("🧰️framework/🛍️products/💻️os/🔨️modules/**/📐️Canvas2dHost/🎨️paint/🟦️.ts").scanSync(".").next().value!;
const fixture=new Bun.Glob("🧰️framework/🛍️products/💻️os/🔨️modules/**/📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎨️paint/pattern-affine.json").scanSync(".").next().value!;
const {drawSceneNode}=await import(`${process.cwd()}/${root}`),law=await Bun.file(fixture).json();
Object.assign(globalThis,{Path2D,DOMMatrix});
const source=createCanvas(...law.tilePixels),src=source.getContext("2d");law.tileColors.forEach((c:string,i:number)=>{src.fillStyle=c;src.fillRect(i*law.tilePixels[0]/2,0,law.tilePixels[0]/2,law.tilePixels[1])});const image=await loadImage(source.toBuffer("image/png"));
const canvas=createCanvas(...law.canvas),ctx=canvas.getContext("2d");
const pattern=(matrix:number[],opacity:number)=>({kind:"pattern",asset:"tile",width:law.tileSize[0],height:law.tileSize[1],transform:matrix,opacity});
drawSceneNode(ctx,{segments:law.segments,transform:law.nodeMatrix,fill:pattern(law.tileMatrix,law.fillOpacity),stroke:{width:law.strokeWidth,paint:pattern(law.strokeMatrix,law.strokeOpacity)}},new Map([["source",image]]),1,new Map([["tile","source"]]));
const matrix=(v:number[])=>`matrix(${v.join(" ")})`;
const tile=(id:string,v:number[])=>`<pattern id="${id}" patternUnits="userSpaceOnUse" width="${law.tileSize[0]}" height="${law.tileSize[1]}" patternTransform="${matrix(v)}"><rect width="${law.tileSize[0]/2}" height="${law.tileSize[1]}" fill="${law.tileColors[0]}"/><rect x="${law.tileSize[0]/2}" width="${law.tileSize[0]/2}" height="${law.tileSize[1]}" fill="${law.tileColors[1]}"/></pattern>`;
const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="${law.canvas[0]}" height="${law.canvas[1]}"><defs>${tile("f",law.tileMatrix)}${tile("s",law.strokeMatrix)}</defs><path d="${law.path}" transform="${matrix(law.nodeMatrix)}" fill="url(#f)" fill-opacity="${law.fillOpacity}" stroke="url(#s)" stroke-opacity="${law.strokeOpacity}" stroke-width="${law.strokeWidth}"/></svg>`;
const reference=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer(),actual=ctx.getImageData(0,0,...law.canvas).data,[width,height]=law.canvas;
let compared=0,failed=0,maxDelta=0;const alphas=new Map<number,number>();const same=(a:number,b:number)=>[0,1,2,3].every(c=>reference[a+c]===reference[b+c]);
for(let y=1;y<height-1;y++)for(let x=1;x<width-1;x++){const at=(y*width+x)*4;if(reference[at+3]===0)continue;let flat=true;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)if(!same(at,((y+dy)*width+x+dx)*4))flat=false;if(!flat)continue;compared++;alphas.set(reference[at+3]!,1+(alphas.get(reference[at+3]!)??0));const delta=Math.max(...[0,1,2,3].map(c=>Math.abs(reference[at+c]!-actual[at+c]!)));maxDelta=Math.max(maxDelta,delta);if(delta>law.tolerance){if(failed<4) console.log({x,y,reference:[...reference.subarray(at,at+4)],actual:[...actual.slice(at,at+4)]});failed++;}}
console.log({compared,failed,maxDelta,alphas:[...alphas]});assert.ok(compared>=law.minimumSamples,"enough independent stable interior pixels");assert.equal(failed,0,"transformed tile fill and stroke pixels match independent SVG renderer");
