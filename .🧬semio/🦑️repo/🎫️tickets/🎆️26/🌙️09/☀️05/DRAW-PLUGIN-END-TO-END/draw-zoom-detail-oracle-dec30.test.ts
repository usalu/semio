import { expect, test } from "bun:test";
import sharp from "sharp";
import { fixture, makeReferences, inspectCapture, makeCapture } from "./draw-zoom-detail-oracle-dec30.mjs";

async function boxTier(source:Buffer, side:number) {
 const {width,height,region}=fixture, h=height*side/width, out=Buffer.alloc(side*h*3);
 for(let y=0;y<h;y++)for(let x=0;x<side;x++){const sum=[0,0,0];let n=0;for(let yy=Math.floor(y*height/h);yy<Math.floor((y+1)*height/h);yy++)for(let xx=Math.floor(x*width/side);xx<Math.floor((x+1)*width/side);xx++){for(let c=0;c<3;c++)sum[c]+=source[(yy*width+xx)*3+c]!;n++;}for(let c=0;c<3;c++)out[(y*side+x)*3+c]=Math.floor(sum[c]!/n);}
 return sharp(out,{raw:{width:side,height:h,channels:3}}).resize({width,height,kernel:"cubic"}).extract(region).raw().toBuffer();
}

test("full resolution wins against the 2048 preview; degraded and malformed controls fail", async () => {
 const refs = await makeReferences();
 const full = await makeCapture(refs.full);
 const lowBox = await makeCapture(await boxTier(refs.source,2048));
 const qualityBox = await makeCapture(await boxTier(refs.source,3072));
 const preview = await makeCapture(refs.preview);
 const quality = await makeCapture(refs.quality);
 const fullResult = await inspectCapture(full, refs);
 expect(fullResult.accepted).toBe(true); expect(fullResult.fullRmse).toBe(0);
 const qualityResult=await inspectCapture(quality,refs); expect(qualityResult.accepted).toBe(true); expect(qualityResult.qualityRmse).toBe(0);
 expect((await inspectCapture(lowBox,refs)).accepted).toBe(false);
 expect((await inspectCapture(qualityBox,refs)).accepted).toBe(true);
 const lowResult = await inspectCapture(preview, refs); expect(lowResult.accepted).toBe(false); expect(fullResult.previewRmse).toBeGreaterThan(fixture.minimumImprovement);
 const independentlyExtracted = await sharp(refs.source,{raw:{width:fixture.width,height:fixture.height,channels:3}}).png().toBuffer().then(buffer => sharp(buffer).extract(fixture.region).raw().toBuffer());
 expect(independentlyExtracted.equals(refs.full)).toBe(true);
 const smooth = await sharp(refs.full,{raw:{width:fixture.region.width,height:fixture.region.height,channels:3}}).resize({width:512,height:256,kernel:"cubic"}).png().toBuffer();
 expect((await inspectCapture(smooth,refs)).accepted).toBe(true);
 const blank = await sharp({create:{width:fixture.region.width*fixture.scale,height:fixture.region.height*fixture.scale,channels:3,background:"#808080"}}).png().toBuffer();
 expect((await inspectCapture(blank,refs)).accepted).toBe(false);
 const transparent = await sharp(refs.full,{raw:{width:fixture.region.width,height:fixture.region.height,channels:3}}).ensureAlpha(0).resize({width:512,height:256,kernel:"nearest"}).png().toBuffer();
 await expect(inspectCapture(transparent,refs)).rejects.toThrow();
 const impostor=Buffer.from(refs.full);for(let y=8;y<fixture.region.height-8;y++)for(let x=8;x<fixture.region.width-8;x++)for(let c=0;c<3;c++){const i=(y*fixture.region.width+x)*3+c;impostor[i]=255-impostor[i]!;}
 expect((await inspectCapture(await makeCapture(impostor),refs)).accepted).toBe(false);
 const flipped = await sharp(full).flop().png().toBuffer(); expect((await inspectCapture(flipped,refs)).accepted).toBe(false);
 await expect(inspectCapture(await sharp(full).resize({width:8,height:8}).png().toBuffer(),refs)).rejects.toThrow();
 await expect(inspectCapture(Buffer.from("invalid"),refs)).rejects.toThrow();
 await expect(inspectCapture(Buffer.alloc(fixture.maximumCaptureBytes+1),refs)).rejects.toThrow();
 const metadata = await sharp(full).metadata(); expect([metadata.width,metadata.height]).toEqual([512,256]);
});
