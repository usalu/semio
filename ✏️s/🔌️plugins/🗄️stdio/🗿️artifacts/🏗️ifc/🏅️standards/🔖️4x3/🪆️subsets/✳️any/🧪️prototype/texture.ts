import {textureCornerWinding} from "./viewport-texture-side.ts";
import {markOwnedViewportTexture} from "./viewport-texture-residency.ts";
import {buildMixedRepeatAtlas,type MixedRepeatAtlas} from "./viewport-repeat-atlas.ts";
import type { IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";
import { IfcGeometryGraph, type IfcExchangeDiagnostic, type IfcTriangleMesh } from "../🚪️io/geometry.ts";
import { composeIfc4x3TextureFromGraph, makeIfcTextureSourceComposer, type IfcDirectTexturePayload } from "../🚪️io/texture-compose.ts";
import { discoverIfc4x3TextureMapsFromGraph } from "../🚪️io/texture-discovery.ts";
import { ifcCheckpoint, type IfcIoControl } from "../🚪️io/step.ts";
import type { ViewTexture } from "./render.ts";

export type TexturePreviewSource = { read: () => Promise<string | undefined>; changedRecords?: ReadonlySet<bigint> };

/** 🧷 Shares a lazy native STEP read for consumers of one preview operation. */
export function createIfcTexturePreviewSource(read:TexturePreviewSource["read"],changedRecords?:ReadonlySet<bigint>):TexturePreviewSource {
 let pending:Promise<string|undefined>|undefined;
 return {changedRecords,read:()=>pending??=Promise.resolve().then(read)};
}

export type PreviewTextures = {
  textures: Map<IfcTriangleMesh, ViewTexture>;
  refused: boolean;
  transformed: boolean;
  findings: IfcExchangeDiagnostic[];
};

/** 📦 Bounds the retained canvas pixels and authored texture corner storage. */
export function canRetainIfcTypeTextures(value:PreviewTextures|undefined):boolean {
 if(value?.refused||value?.transformed)return false;
 let bytes=0;
 for(const layer of value?.textures.values()??[]){
  if(layer.mixed)return false;
  bytes+=layer.image.width*layer.image.height*4+layer.corners.length*64;
  if(bytes>1024*1024)return false;
 }
 return true;
}

/** 🧭 Create a viewport-only texture when every authored corner matches the rendered mesh. */
async function prepareTexture(mesh: IfcTriangleMesh, payload: IfcDirectTexturePayload, control: IfcIoControl, remainingBytes: number): Promise<ViewTexture | undefined> {
  const { cornerUV, positionIndices, width, height, rgba } = payload;
  if (cornerUV.length !== mesh.indices.length || positionIndices.length !== mesh.indices.length || cornerUV.length % 3 !== 0) return undefined;
  const corners: ViewTexture["corners"] = [];
  const mayRepeat = payload.repeatS && payload.repeatT, mixed = payload.repeatS !== payload.repeatT;
  const lower = mayRepeat || mixed ? -64 : 0, upper = mayRepeat || mixed ? 64 : 1;
  let repeatBoth = payload.repeatBoth === true, escaped = false;
  let minU = Infinity,maxU = -Infinity,minV = Infinity,maxV = -Infinity;
  let winding = 3, reverse = false;
  for (let index = 0; index < cornerUV.length; index++) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "prototype-texture", index, cornerUV.length);
    const corner=index%3;
    if(corner===0){const match=textureCornerWinding(positionIndices,mesh.indices,index);winding&=match;if(!winding)return;reverse=match===2;}
    const [u, v] = cornerUV[reverse&&corner?index+3-2*corner:index]!;
    if (!Number.isFinite(u) || !Number.isFinite(v) || u < lower || u > upper || v < lower || v > upper) return undefined;
    escaped ||= u < 0 || u > 1 || v < 0 || v > 1;
    const x=u*width,y=v*height;
    if(mixed){minU=Math.min(minU,x);maxU=Math.max(maxU,x);minV=Math.min(minV,y);maxV=Math.max(maxV,y);}
    corners.push([x,y]);
  }
  repeatBoth ||= mayRepeat && escaped;
  let atlas:MixedRepeatAtlas|undefined;
  if(mixed&&escaped){
    if(!(minU<maxU&&minV<maxV))return undefined;
    const work=buildMixedRepeatAtlas(payload.repeatS?"s":"t",{minU,maxU,minV,maxV},width,height,rgba,{signal:control.signal,maxTexels:Math.min(1_048_576,Math.floor(remainingBytes/4)),rows:16});
    for(;;){
      const step=work.next();
      if(step.done){atlas=step.value;break;}
      await ifcCheckpoint(control,"prototype-mixed-texture",step.value.completed,step.value.total);
    }
    if(!atlas)return undefined;
  }
  const image = document.createElement("canvas");
  image.width = atlas?.width??width;
  image.height = atlas?.height??height;
  const context = image.getContext("2d");
  if (!context) return undefined;
  const pixels = context.createImageData(image.width,image.height);
  pixels.data.set(atlas?.rgba??rgba);
  context.putImageData(pixels, 0, 0);
  markOwnedViewportTexture(image);
  return { image, corners, ...(payload.surfaceSide?{surfaceSide:payload.surfaceSide}:{}), ...atlas ? {mixed:{image,axis:atlas.axis,offsetU:atlas.offsetU,offsetV:atlas.offsetV}} : repeatBoth ? { repeatBoth: true as const } : {} };
}

/** 🎨 Resolve direct textures within the browser preview's request and pixel grants. */
export async function prepareTextures(snapshot: IfcSnapshot, meshes: IfcTriangleMesh[], control: IfcIoControl, source?: TexturePreviewSource): Promise<PreviewTextures> {
  const result: PreviewTextures = { textures: new Map(), refused: false, transformed: false, findings: [] };
  if (!meshes.length) return result;
  const admitted = await IfcGeometryGraph.capture(snapshot, control);
  if (!admitted.artifact) return { ...result, refused: true, findings: admitted.diagnostics };
  const graph = admitted.artifact;
  const byItem = new Map<bigint, IfcTriangleMesh[]>();
  for (const [index, mesh] of meshes.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "prototype-texture-items", index, meshes.length);
    if (graph.textureMapsFor(mesh.entityId).next().done) continue;
    const linked = byItem.get(mesh.entityId);
    if (linked) linked.push(mesh);
    else if (byItem.size === 16) {
      if (!result.refused) result.findings.push({ code: "texture.preview-budget", severity: "warning", message: "The preview supports up to 16 direct texture maps", entityIds: [mesh.entityId] });
      result.refused = true;
    }
    else byItem.set(mesh.entityId, [mesh]);
  }
  const discovery = await discoverIfc4x3TextureMapsFromGraph(graph, [...byItem.keys()], control);
  result.findings.push(...discovery.diagnostics);
  result.refused ||= discovery.diagnostics.length > 0;
  const maps = discovery.artifact ?? [];
  const sourceCompose = source ? await makeIfcTextureSourceComposer(graph, maps.flatMap(row=>row.mapId===undefined?[]:[row.mapId]), source.read, control, true, source.changedRecords) : undefined;
  let remainingBytes = 32 * 1024 * 1024, remainingCorners = 1_000_000;
  for (const { itemId, mapId } of maps) {
    if (mapId === undefined) continue;
    const outcome = sourceCompose ? await sourceCompose(itemId,mapId,control) : await composeIfc4x3TextureFromGraph(graph, itemId, mapId, control);
    result.findings.push(...outcome.diagnostics);
    result.transformed ||= outcome.diagnostics.some(diagnostic => diagnostic.code === "texture.transform-unsupported");
    const payload = outcome.artifact;
    if (!payload || payload.rgba.length > remainingBytes) {
      result.refused ||= !outcome.diagnostics.some(diagnostic => diagnostic.code === "texture.transform-unsupported");
      if (payload) result.findings.push({ code: "texture.preview-budget", severity: "warning", message: "The image exceeds the remaining pixel preview budget", entityIds: [itemId, mapId] });
      continue;
    }
    remainingBytes -= payload.rgba.length;
    let unmatched = false;
    for (const mesh of byItem.get(itemId) ?? []) {
      if (mesh.indices.length > remainingCorners) {
        result.refused = true;
        result.findings.push({ code: "texture.preview-budget", severity: "warning", message: "The mesh exceeds the remaining texture coordinate budget", entityIds: [itemId, mapId] });
        break;
      }
      remainingCorners -= mesh.indices.length;
      const prepared = await prepareTexture(mesh, payload, control, remainingBytes);
      if (prepared) {
        if(prepared.mixed)remainingBytes-=prepared.image.width*prepared.image.height*4;
        result.textures.set(mesh, prepared);
      }else unmatched = true;
    }
    if (unmatched) {
      result.refused = true;
      result.findings.push({ code: "texture.preview-corners", severity: "warning", message: "The authored texture coordinates do not match this preview mesh or fall outside the supported range", entityIds: [itemId, mapId] });
    }
  }
  return result;
}
