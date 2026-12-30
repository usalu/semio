import sharp from "sharp";
import { readFile, mkdir, writeFile, stat } from "node:fs/promises";
import fixture from "./draw-zoom-detail-fixture-dec30.json" with { type: "json" };

export { fixture };
const { width, height, region, scale } = fixture;
const pixels = region.width * region.height;
if (width !== 4096 || height !== 128 || region.left !== 1984 || region.top !== 32 || region.width !== 128 || region.height !== 64 || scale !== 4 || fixture.previewSide !== 2048) throw Error("invalid fixture bounds");

export function sourcePixels() {
 const bytes = Buffer.alloc(width * height * 3);
 for (let y=0;y<height;y++) for (let x=0;x<width;x++) {
  const localX=x-region.left, localY=y-region.top; let color=fixture.background;
  if (localX>=0 && localX<region.width && localY>=0 && localY<region.height) {
   const cornerX=localX<8?0:localX>=region.width-8?1:-1, cornerY=localY<8?0:localY>=region.height-8?1:-1;
   color=cornerX>=0 && cornerY>=0 ? fixture.fiducials[cornerY*2+cornerX] : ((localY<21 ? localX : localY<42 ? localY : localX+localY)%3===0) ? fixture.light : fixture.dark;
  }
  const at=(y*width+x)*3; bytes[at]=color[0];bytes[at+1]=color[1];bytes[at+2]=color[2];
 }
 return bytes;
}
const raw = data => sharp(data,{raw:{width,height,channels:3},limitInputPixels:width*height});
export async function makeReferences() {
 const source=sourcePixels();
 const full=await raw(source).extract(region).raw().toBuffer();
 const tier = async side => { const reduced=await raw(source).resize({width:side,height:side/32,kernel:"lanczos3"}).raw().toBuffer(); return sharp(reduced,{raw:{width:side,height:side/32,channels:3}}).resize({width,height,kernel:"cubic"}).extract(region).raw().toBuffer(); };
 return {source,full,preview:await tier(fixture.previewSide),quality:await tier(fixture.qualitySide)};
}
export async function makeCapture(data) {
 if (data.length !== pixels*3) throw Error("invalid reference");
 return sharp(data,{raw:{width:region.width,height:region.height,channels:3}}).resize({width:region.width*scale,height:region.height*scale,kernel:"nearest"}).png().toBuffer();
}
export async function inspectCapture(capture, refs) {
 if (!Buffer.isBuffer(capture) || capture.length===0 || capture.length>fixture.maximumCaptureBytes) throw Error("invalid capture size");
 const image=sharp(capture,{limitInputPixels:region.width*region.height*scale*scale,failOn:"error"});
 const meta=await image.metadata();
 if (meta.format!=="png" || meta.width!==region.width*scale || meta.height!==region.height*scale) throw Error("invalid capture extent");
 const rgb=await image.toColourspace("srgb").ensureAlpha().raw().toBuffer({resolveWithObject:true});
 if (rgb.info.channels!==4 || refs.full.length!==pixels*3 || refs.preview.length!==pixels*3) throw Error("invalid raster");
 let full=0, preview=0, quality=0, fiducial=0, fiducialCount=0, total=0, squared=0, count=0;
 for (let y=0;y<region.height;y++) for(let x=0;x<region.width;x++) {
  const sample=((y*scale+Math.floor(scale/2))*rgb.info.width+x*scale+Math.floor(scale/2))*4, reference=(y*region.width+x)*3;
  if (rgb.data[sample+3] < 250) throw Error("non-opaque capture");
  for(let c=0;c<3;c++){const value=rgb.data[sample+c];full+=(value-refs.full[reference+c])**2;preview+=(value-refs.preview[reference+c])**2; quality+=(value-refs.quality[reference+c])**2;
   if ((x<8 || x>=region.width-8) && (y<8 || y>=region.height-8)) {fiducial+=(value-refs.full[reference+c])**2;fiducialCount++;}
   if (c===0 && x>=10 && x<region.width-10 && y>=10 && y<region.height-10) {total+=value;squared+=value*value;count++;}}
 }
 const fullRmse=Math.sqrt(full/(pixels*3)),previewRmse=Math.sqrt(preview/(pixels*3)),qualityRmse=Math.sqrt(quality/(pixels*3));
 const fiducialRmse=Math.sqrt(fiducial/fiducialCount), contrast=Math.sqrt(Math.max(0,squared/count-(total/count)**2));
 let sum=0,sq=0,n=0;for(let y=10;y<region.height-10;y++)for(let x=10;x<region.width-10;x++){const value=refs.preview[(y*region.width+x)*3];sum+=value;sq+=value*value;n++;}
 const previewContrast=Math.sqrt(Math.max(0,sq/n-(sum/n)**2));
 return {accepted:fiducialRmse<=fixture.maxFiducialRmse && contrast>=fixture.minimumContrast && contrast-previewContrast>=fixture.minimumContrastGain && (fullRmse<=fixture.maxFullRmse || (qualityRmse<=fixture.maxQualityRmse && previewRmse-qualityRmse>=fixture.minimumQualityAdvantage)),fullRmse,previewRmse,qualityRmse,fiducialRmse,contrast,previewContrast};
}
if (import.meta.main) {
 const [action, path] = process.argv.slice(2), refs=await makeReferences();
 if (action==="prepare" && path) { await mkdir(path,{recursive:true}); await writeFile(`${path}/zoom-detail-source.png`,await raw(refs.source).png().toBuffer()); await writeFile(`${path}/zoom-detail-full-control.png`,await makeCapture(refs.full)); await writeFile(`${path}/zoom-detail-preview-control.png`,await makeCapture(refs.preview)); await writeFile(`${path}/zoom-detail-quality-control.png`,await makeCapture(refs.quality)); }
 else if (action==="check" && path) { const file=await stat(path); if (!file.isFile() || file.size>fixture.maximumCaptureBytes) throw Error("invalid capture size"); const result=await inspectCapture(await readFile(path),refs); console.log(JSON.stringify(result)); if(!result.accepted)process.exitCode=1; }
 else throw Error("usage: prepare <generated-directory> | check <capture.png>");
}
