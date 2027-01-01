/** 🖥️ Binds ticket-local raster evidence to the exact visible application frame. */
import assert from "node:assert/strict";
import {dirname,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {renderSourcePath} from "./ifc-texture-repeat-render-overlay.ts";
import {textureRasterSource} from "./ifc-texture-raster-overlay.ts";
import {candidateUpdates} from "./ifc-standalone-r370-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath);
const anchor=(text:string,before:string,after:string)=>{
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
};
let app=candidateUpdates.get(appPath)!;
app=anchor(app,"const reusable = drawn && sameFrameInput(drawn.input,input) ? drawn : undefined;",
 "const probeActive=rasterProbe.__ifcRasterProbeEnabled===true&&view.meshes.length<=2048&&!!view.textures?.size;\n  const reusable = !probeActive&&drawn&&sameFrameInput(drawn.input,input)?drawn:undefined;");
app=anchor(app,"type Camera, type MeshBounds, type Point, type PreviewFace, type ViewTexture",
 "type Camera, type MeshBounds, type Point, type PreviewFace, type RasterObservation, type RasterObserver, type ViewTexture");
app=anchor(app,"let rendered: RenderedFrame | undefined;",`let rendered: RenderedFrame | undefined;
const rasterProbe=globalThis as typeof globalThis&{
 __ifcRasterProbeEnabled?:boolean;
 __ifcReadRasterFrame?:()=>unknown;
};`);
app=anchor(app,`  let intermediate: ((faces: PreviewFace[]) => Generator<number, void>) | undefined;
  const render =`,`  let intermediate: ((faces: PreviewFace[]) => Generator<number, void>) | undefined;
  const witnessed:RasterObservation[]=[];
  const observedTexture=probeActive?view.textures?.entries().next().value:undefined;
  const source=current.source,revision=source.history?.revision??0,edit=editIdentity;
  const liveRaster=()=>model===current&&current.source===source&&(source.history?.revision??0)===revision&&editIdentity===edit;
  const observer:RasterObserver|undefined=observedTexture&&{
    mesh:observedTexture[0],texture:observedTexture[1],limit:64,isCurrent:liveRaster,receive:row=>witnessed.push(row),
  };
  const render =`);
app=anchor(app,"drawPreview(target, settings, interruptible, projection.project, intermediate);",
 "drawPreview(target, settings, interruptible, projection.project, intermediate, observer);");
app=anchor(app,"    frameFailure = undefined; updateFrameFailure();\n  };",`    if(observer){
      const published=rendered;
      const accepted=witnessed.filter(row=>row.isCurrent());
      rasterProbe.__ifcReadRasterFrame=()=>{
        if(rendered!==published||!liveRaster()||!sameFrameInput(input,frameInput())||!accepted.length)return;
        const rows=accepted.filter(row=>row.isCurrent()).map(row=>({
          side:row.side,cornerOffset:row.face.cornerOffset,sourceIndices:row.sourceIndices,source:row.source,corners:row.corners,
        }));
        if(rows.length)return {typeId:typePreview?.id??null,revision,section:section??null,rows};
      };
    }else if(rasterProbe.__ifcRasterProbeEnabled===true&&!reusable)rasterProbe.__ifcReadRasterFrame=undefined;
    frameFailure = undefined; updateFrameFailure();
  };`);
const original=textureRasterSource();
const renderer=anchor(anchor(original,"type RasterObservation=Readonly<","export type RasterObservation=Readonly<"),
 "type RasterObserver=Readonly<","export type RasterObserver=Readonly<");
export const updates=new Map(candidateUpdates);
updates.set(appPath,app);updates.set(renderSourcePath,renderer);
if(import.meta.main){
 assert.notEqual(process.argv[2],"--plan","The raster probe is test-only");
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),
  scope:"ifc-standalone-raster-publication-probe",updates,plan:[],planFile:"ifc-standalone-r973-plan.json",
 });
}
