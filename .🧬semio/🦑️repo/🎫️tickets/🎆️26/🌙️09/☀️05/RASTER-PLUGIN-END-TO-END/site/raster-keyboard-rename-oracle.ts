import sharp from "sharp";
import fixture from "./raster-keyboard-rename.fixture.json";

/** 🖼️ Independently composes the neutral source over a transparent document. */
export async function renamePixelsV1(): Promise<Buffer> {
 const [width,height]=fixture.canvas as [number,number], [w,h]=fixture.image as [number,number];
 const [r,g,b,a]=fixture.rgba as [number,number,number,number];
 const input=await sharp({create:{width:w,height:h,channels:4,background:{r,g,b,alpha:a/255}}}).png().toBuffer();
 return sharp({create:{width,height,channels:4,background:{r:0,g:0,b:0,alpha:0}}}).composite([{input,left:(width-w)/2,top:(height-h)/2}]).raw().toBuffer();
}
