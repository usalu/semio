/** 🔬 Exposes ticket-local diagnostics from the actual preview clip and draw path. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname } from "node:path";
import { renderSourcePath,textureRepeatRendererSource } from "./ifc-texture-repeat-render-overlay.ts";

const diagnostic=String.raw`type RasterPoint=Readonly<Point>;
type RasterCorner=Readonly<{world:RasterPoint;screen:RasterPoint;weights:RasterPoint;uv:Readonly<Texel>}>;
type RasterObservation=Readonly<{
 mesh:IfcTriangleMesh;texture:ViewTexture;face:PreviewFace;sourceIndices:readonly number[];
 source:readonly RasterPoint[];corners:readonly RasterCorner[];section:Readonly<SectionPlane>|undefined;
 side:"positive"|"negative"|"indeterminate";isCurrent:()=>boolean;
}>;
type RasterObserver=Readonly<{mesh:IfcTriangleMesh;texture:ViewTexture;limit:number;isCurrent?:()=>boolean;receive:(row:RasterObservation)=>void}>;
const rasterCopy=<T extends readonly number[]>(numbers:T)=>Object.freeze([...numbers]) as unknown as Readonly<T>;
const rasterEqual=(left:readonly number[],right:readonly number[])=>left.length===right.length&&left.every((value,index)=>value===right[index]);
const rasterPoint=(p:readonly number[])=>p.every(Number.isFinite);

function observeRaster(frame:Frame,observer:RasterObserver|undefined){
 if(!observer||!Number.isInteger(observer.limit)||observer.limit<1||observer.limit>1024)return;
 const {camera,section,view,width,height,wireframe}=frame;
 const {center,radius,textures}=view;
 const settings={camera:{...camera},view:{center:[...center] as Point,radius},width,height};
 const clip=section&&Object.freeze({...section});
 const canonical=previewProjection(settings).project;
 const rows:RasterObservation[]=[];
 let retired=false;
 function current(){
  if(retired)return false;
  const actual=frame.section;
  try {
   retired=!(observer!.isCurrent?.()??true)||frame.view!==view||frame.wireframe!==wireframe||
    settings.width!==frame.width||settings.height!==frame.height||
    settings.view.radius!==view.radius||!rasterEqual(settings.view.center,view.center)||
    (Object.keys(settings.camera) as (keyof Camera)[]).some(key=>settings.camera[key]!==frame.camera[key])||
    !(clip ? actual&&clip.axis===actual.axis&&clip.offset===actual.offset&&clip.side===actual.side : !actual)||
    view.textures!==textures||textures?.get(observer!.mesh)!==observer!.texture;
  }catch{retired=true;}
  return !retired;
 }
 function record(mesh:IfcTriangleMesh,face:PreviewFace,clipped?:SectionTriangle){
  if(rows.length>=observer!.limit||mesh!==observer!.mesh||face.texture!==observer!.texture||!current())return;
  const raw=[0,1,2].map(corner=>{
   const index=mesh.indices[face.cornerOffset+corner]!;
   return {index,point:mesh.positions[index]!,uv:face.texture!.corners[face.cornerOffset+corner]!};
  });
  const corners:RasterCorner[]=[];
  for(let corner=0;corner<3;corner++){
   const source=raw[corner]!;
   const entry=clipped?.[corner],world=entry?.position??source.point;
   const screen=face.points[corner]!,weights=entry?.barycentric??[0,1,2].map(index=>index===corner?1:0) as Point;
   const uv=face.uv?.[corner]??source.uv;
   if(!world||!uv||![world,screen,weights,uv].every(rasterPoint)||!rasterEqual(canonical(world),screen))return;
   corners.push(Object.freeze({world:rasterCopy(world),screen:rasterCopy(screen),weights:rasterCopy(weights),uv:rasterCopy(uv)}));
  }
  if(raw.some(row=>!row.point||!row.uv||!rasterPoint(row.point)||!rasterPoint(row.uv)))return;
  const [a,b,c]=face.points, left=(b[0]-a[0])*(c[1]-a[1]),right=(b[1]-a[1])*(c[0]-a[0]),area=left-right;
  const extent=Math.max(1,...face.points.flatMap(point=>[Math.abs(point[0]),Math.abs(point[1])]));
  const tolerance=32*Number.EPSILON*extent*extent;
  const side=!Number.isFinite(area)||Math.abs(area)<=tolerance?"indeterminate":area>0?"positive":"negative";
  const texture=face.texture,offset=face.cornerOffset;
  const sourceIndices=Object.freeze(raw.map(row=>row.index)),source=Object.freeze(raw.map(row=>rasterCopy(row.point)));
  const rawUv=raw.map(entry=>rasterCopy(entry.uv));
  let stale=false;
  function isCurrent(){
   if(stale||!current())return false;
   stale=face.texture!==texture||face.cornerOffset!==offset||!view.meshes.includes(mesh)||!sourceIndices.every((index,corner)=>{
    const position=mesh.positions[index],uv=texture!.corners[offset+corner];
    const screen=face.points[corner],publishedUv=face.uv?.[corner]??uv;
    return mesh.indices[offset+corner]===index&&position&&uv&&screen&&publishedUv&&rasterEqual(position,source[corner]!)&&
     rasterEqual(uv,rawUv[corner]!)&&rasterEqual(screen,corners[corner]!.screen)&&rasterEqual(publishedUv,corners[corner]!.uv);
   });
   return !stale;
  }
  rows.push(Object.freeze({mesh,texture,face,sourceIndices,source,corners:Object.freeze(corners),section:clip,side,isCurrent}));
 }
 return {record,publish(){
  if(!current())return;
  for(const row of rows)if(row.isCurrent())observer.receive(row);
 }};
}

`;
/** 🎬 Installs an opt-in bounded projection observer without changing texture admission or paint. */
export function textureRasterSource():string{
 const installed=readFileSync(renderSourcePath,"utf8");
 const pin=createHash("sha256").update(installed).digest("hex");
 let source=pin==="9182b05212f45cf3a6d846b1ff3b636adfafb4f3196e75c6a9e5a04db8cdc71b"?installed:textureRepeatRendererSource();
 const replace=(before:string,after:string)=>{
  assert.equal(source.split(before).length,2,before);
  source=source.replace(before,()=>after);
 };
 const anchor="/** 🎨 Prepare all faces and paint in stable depth order, with bounded work between yields. */";
 replace(anchor,diagnostic+anchor);
 replace("Generator<number, void>): Generator<number, PreviewFace[]> {\n  const { pixelRatio",
  "Generator<number, void>,observer?:RasterObserver): Generator<number, PreviewFace[]> {\n  const observation=observeRaster(frame,observer);\n  const { pixelRatio");
 replace("rememberOriginal(face,mesh,57);faces.push(face);}\n      else", "rememberOriginal(face,mesh,57);faces.push(face);observation?.record(mesh,face);}\n      else");
 replace("rememberOriginal(face,mesh,originalCorners(clipped,source));faces.push(face);","rememberOriginal(face,mesh,originalCorners(clipped,source));faces.push(face);observation?.record(mesh,face,clipped);");
 replace("return yield* paintPreviewFaces(context, faces, frame, pickIndex);","const painted=yield* paintPreviewFaces(context, faces, frame, pickIndex);\n  observation?.publish();\n  return painted;");
 return source;
}

/** 🧩 Runs the exact virtual renderer in the test runtime. */
export async function loadTextureRasterWitness(){
 const result=await Bun.build({entrypoints:[renderSourcePath],format:"esm",target:"bun",plugins:[{
  name:"ifc-texture-raster-observation",setup(builder){
   builder.onLoad({filter:/[/\\\\]render[.]ts$/u},({path})=>path===renderSourcePath?
    { contents:textureRasterSource(),loader:"ts",resolveDir:dirname(path) }:undefined);
  }
 }]});
 assert.equal(result.success,true,result.logs.map(log=>log.message).join("\n"));
 assert.equal(result.outputs.length,1);
 return import("data:text/javascript;base64,"+Buffer.from(await result.outputs[0]!.text()).toString("base64"));
}
