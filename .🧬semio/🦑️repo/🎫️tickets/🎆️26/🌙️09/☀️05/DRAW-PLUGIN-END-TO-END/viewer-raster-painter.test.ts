/** 🖼️ Exercises the actual prepared-raster worker and canvas painter against Sharp pixels. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import sharp from "sharp";
import {createCanvas,loadImage} from "@napi-rs/canvas";
import schema from "./viewer-raster-painter.schema.json";
const root=resolve(import.meta.dir,"../../../../../../..");
const scene=resolve(root,"✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene");
const fixture=await Bun.file(resolve(scene,"🖼️asset/🧪️tests/🔣️.json")).json();
const {PreparedRasterSourceWork}=await import(resolve(scene,"🧵️mounted/🖼️asset/🟦️.ts"));
const {RetainedWorkLedger}=await import(resolve(root,"🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts"));
const {drawSceneNode}=await import(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts"));
test("completed prepared image paints its independent raster; asset id alone does not",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 const asset={id:fixture.id,image:{width:fixture.width,height:fixture.height,pixels:Uint8Array.from(fixture.original)}};
 const grant={maximumItems:1_000_000,maximumCopyBytes:1<<20,maximumCapacityBytes:1<<20,maximumReleaseBytes:1<<20,maximumDepth:128};
 const turn=(owner:{advance(items:number,ledger:InstanceType<typeof RetainedWorkLedger>):{done:boolean}})=>owner.advance(4096,new RetainedWorkLedger(grant));
 const work=new PreparedRasterSourceWork(asset,8192,8192);
 while(!turn(work).done){}
 const done=work.intoRetirement(),output=done.output!;
 expect(output.asset).toBe(asset);
 const src=new TextDecoder().decode(output.uri.bytes);
 const image=await loadImage(Buffer.from(src.slice(src.indexOf(",")+1),"base64"));
 const original=await sharp(Buffer.from(src.slice(src.indexOf(",")+1),"base64")).ensureAlpha().raw().toBuffer();
 const canvas=createCanvas(fixture.width,fixture.height),ctx=canvas.getContext("2d");
 const cache=new Map([[src,image]]);
 const old={image:{assetId:fixture.id,width:fixture.width,height:fixture.height}};
 drawSceneNode(ctx,old,cache);
 expect(Array.from(ctx.getImageData(0,0,fixture.width,fixture.height).data)).not.toEqual(Array.from(original));
 const projected={image:{src,width:fixture.width,height:fixture.height}};
 drawSceneNode(ctx,projected,cache);
 expect(Array.from(ctx.getImageData(0,0,fixture.width,fixture.height).data)).toEqual(Array.from(original));
 expect(Array.from(original)).toEqual(fixture.original);
 while(!done.job.terminalIsEmpty())turn(done.job);
 while(!output.uri.terminalIsEmpty())turn(output.uri);
});
