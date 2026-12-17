import Ajv from "ajv";import sharp from "sharp";import {createCanvas,loadImage} from "@napi-rs/canvas";import {strict as assert} from "node:assert";import {resolve} from "node:path";
const dir=import.meta.dir,root=resolve(dir,"../../../../../../.."),scene=resolve(root,"✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene");
const fixture=await Bun.file(resolve(dir,"viewer-mounted-raster.json")).json(),schema=await Bun.file(resolve(dir,"viewer-mounted-raster.schema.json")).json();assert.equal(new Ajv({strict:true}).compile(schema)(fixture),true);
const {PreparedRasterSourceWork}=await import(resolve(scene,"🧵️mounted/🖼️asset/🟦️.ts"));
const {RetainedWorkLedger}=await import(resolve(root,"🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts"));
const {drawSceneNode}=await import(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts"));
const grant={maximumItems:1_000_000,maximumCopyBytes:1<<20,maximumCapacityBytes:1<<20,maximumReleaseBytes:1<<20,maximumDepth:128};
const turn=(o:any)=>o.advance(4096,new RetainedWorkLedger(grant));
async function prepare(pixel:number[]){const asset={id:fixture.assetId,image:{width:fixture.width,height:fixture.height,pixels:Uint8Array.from(pixel)}};const job=new PreparedRasterSourceWork(asset,8192,8192);while(!turn(job).done){};const retired=job.intoRetirement(),out=retired.output!;const uri=new TextDecoder().decode(out.uri.bytes),bytes=Buffer.from(uri.slice(uri.indexOf(",")+1),"base64");const decoded=await sharp(bytes).ensureAlpha().raw().toBuffer(),image=await loadImage(bytes);assert.deepEqual([...decoded],pixel);return{uri,image,retired,out}}
const sources={before:await prepare(fixture.before),after:await prepare(fixture.after)};
for(const frame of fixture.frames){const source=sources[frame.display as "before"|"after"];const canvas=createCanvas(fixture.width,fixture.height),ctx=canvas.getContext("2d");drawSceneNode(ctx,{image:{src:source.uri,width:fixture.width,height:fixture.height}},new Map([[source.uri,source.image]]));assert.deepEqual([...ctx.getImageData(0,0,fixture.width,fixture.height).data],frame.expected)}
for(const source of Object.values(sources)){while(!source.retired.job.terminalIsEmpty())turn(source.retired.job);while(!source.out.uri.terminalIsEmpty())turn(source.out.uri)}
console.log("real worker and Canvas2d painter match independently decoded old/old/new raster frames");
