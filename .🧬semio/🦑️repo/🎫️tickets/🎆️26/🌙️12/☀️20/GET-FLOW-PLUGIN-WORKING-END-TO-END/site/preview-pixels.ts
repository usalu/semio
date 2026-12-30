import { PNG } from "pngjs";

export type EllipsePixelsV1 = Readonly<{cx:number;cy:number;rx:number;ry:number}>;
/** Pixel comparison only. The caller must independently prove matching frame provenance. */
export function compareEllipsePngV1(before:Uint8Array, after:Uint8Array, ellipse:EllipsePixelsV1) {
 const a=PNG.sync.read(Buffer.from(before)), b=PNG.sync.read(Buffer.from(after));
 if(a.width!==b.width||a.height!==b.height||a.width<2||a.height<2||![ellipse.cx,ellipse.cy,ellipse.rx,ellipse.ry].every(Number.isFinite)||ellipse.rx<=0||ellipse.ry<=0)throw Error("Invalid matched frame geometry");
 let inside=0,outside=0;const quadrants=[0,0,0,0];
 for(let y=0;y<a.height;y++)for(let x=0;x<a.width;x++){
  const i=(y*a.width+x)*4;
  if(Math.max(...[0,1,2,3].map(j=>Math.abs(a.data[i+j]-b.data[i+j])))<16)continue;
  const dx=(x+.5-ellipse.cx)/ellipse.rx,dy=(y+.5-ellipse.cy)/ellipse.ry,d=dx*dx+dy*dy;
  if(Math.abs(d-1)<=.48){inside++;quadrants[(dx>=0?1:0)+(dy>=0?2:0)]++;}else outside++;
 }
 return Object.freeze({inside,outside,quadrants,passed:inside>=8&&quadrants.every(n=>n>=2)&&outside<=Math.floor(inside*.05)});
}
