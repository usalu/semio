import {textureFaceVisible,type TextureSide} from "./viewport-texture-side.ts";
import {paintTiledRepeatPreview} from "./viewport-tiled-preview.ts";
import {paintMixedRepeatAtlas,type MixedAtlasPattern} from "./viewport-repeat-atlas.ts";
import type { IfcTriangleMesh } from "../🚪️io/geometry.ts";
import type { PreviewPickIndex } from "./pick-index.ts";
import { clipSectionTriangle, prepareSectionTriangle, type SectionPlane, type SectionTriangle, type SectionTriangleInput } from "./section.ts";

export type Point = [number, number, number];
type Texel = [number, number];
type FacePaint = { fill: string; opacity: number };
type MeshColour = NonNullable<IfcTriangleMesh["rgba"]>;
export type ViewTexture = { image: HTMLCanvasElement; corners: Texel[]; repeatBoth?: true; mixed?:MixedAtlasPattern; surfaceSide?:TextureSide };
export type PreviewFace = { points: [Point, Point, Point]; paint: FacePaint; depth: number; target?: string; texture?: ViewTexture; cornerOffset: number; uv?: [Texel, Texel, Texel] };
export type Camera = { yaw: number; pitch: number; zoom: number; panX: number; panY: number };
export type MeshBounds = { min: Point; max: Point };

/** 📍 Return an exact source mesh vertex only for an original projected corner. */
const sourceMeshes=new WeakMap<PreviewFace,IfcTriangleMesh>(),sourceCornerMasks=new WeakMap<PreviewFace,number>();
export function previewOriginalMesh(face:PreviewFace):IfcTriangleMesh|undefined{return sourceMeshes.get(face);}
export function previewOriginalVertex(face:PreviewFace,corner:number):Readonly<Point>|undefined{
 const mesh=sourceMeshes.get(face);if(!mesh||!Number.isInteger(corner)||corner<0||corner>2)return;
 const source=((sourceCornerMasks.get(face)??57)>>(2*corner))&3;if(!source)return;
 const index=mesh.indices[face.cornerOffset+source-1];return index===undefined?undefined:mesh.positions[index];
}
function rememberOriginal(face:PreviewFace,mesh:IfcTriangleMesh,corners:number):void{sourceMeshes.set(face,mesh);if(corners!==57)sourceCornerMasks.set(face,corners);}
function originalCorners(clipped:SectionTriangle,source:SectionTriangleInput):number{
 let result=0;for(let corner=0;corner<3;corner++){const vertex=clipped[corner]!;for(let index=0;index<3;index++){if(vertex.barycentric[index]!==1||vertex.barycentric.some((v,i)=>i!==index&&v!==0)||!vertex.position.every((v,i)=>v===source[index]![i]))continue;result|=(index+1)<<(2*corner);break;}}return result;
}

type SnapFrame={faces:readonly PreviewFace[];pickIndex?:PreviewPickIndex;width:number;height:number;pixelRatio:number;wireframe?:boolean;surfaceEdges:boolean};
/** 🧲 Find a provably painted source vertex on the already-hit face within a bounded click-time search. */
export function* snapVisibleVertexSteps(frame:SnapFrame,faceIndex:number,x:number,y:number,limit=2048):Generator<void,Point|undefined>{
 if(frame.wireframe||frame.surfaceEdges||!Number.isFinite(x)||!Number.isFinite(y)||!Number.isFinite(frame.pixelRatio)||!(frame.pixelRatio>0)||!Number.isSafeInteger(limit)||limit<1)return;
 const face=frame.faces[faceIndex];if(!face||face.texture||face.paint.opacity!==1)return;
 const radius=10*frame.pixelRatio,near:{point:Readonly<Point>;screen:Point;distance:number}[]=[];
 for(let corner=0;corner<3;corner++){const point=previewOriginalVertex(face,corner),screen=face.points[corner]!;if(!point||!point.every(Number.isFinite)||!screen.every(Number.isFinite)||screen[0]<0||screen[0]>=frame.width||screen[1]<0||screen[1]>=frame.height)continue;const distance=Math.hypot(screen[0]-x,screen[1]-y);if(distance<=radius)near.push({point,screen,distance});}
 near.sort((a,b)=>a.distance-b.distance);let visited=0;
 const edge=(a:Point,b:Point,x:number,y:number)=>(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);
 const segmentDistance=(a:Point,b:Point,x:number,y:number)=>{const dx=b[0]-a[0],dy=b[1]-a[1],size=dx*dx+dy*dy;if(!Number.isFinite(size))return 0;if(size===0)return Math.hypot(x-a[0],y-a[1]);const along=((x-a[0])*dx+(y-a[1])*dy)/size;if(!Number.isFinite(along))return 0;const t=Math.max(0,Math.min(1,along)),distance=Math.hypot(x-a[0]-t*dx,y-a[1]-t*dy);return Number.isFinite(distance)?distance:0;};
 for(const candidate of near){const [sx,sy]=candidate.screen;
  for(let index=frame.faces.length-1;index>=0;index--){if(++visited>Math.min(limit,2048))return;yield;const other=frame.faces[index];if(!other||other.paint.opacity===0)continue;const [a,b,c]=other.points;if(!a.every(Number.isFinite)||!b.every(Number.isFinite)||!c.every(Number.isFinite))return;
   if(sx<Math.min(a[0],b[0],c[0])-1||sx>Math.max(a[0],b[0],c[0])+1||sy<Math.min(a[1],b[1],c[1])-1||sy>Math.max(a[1],b[1],c[1])+1)continue;
   const area=edge(a,b,c[0],c[1]);if(!Number.isFinite(area)||Math.abs(area)<1e-6)break;const ab=edge(a,b,sx,sy),bc=edge(b,c,sx,sy),ca=edge(c,a,sx,sy);if(!Number.isFinite(ab)||!Number.isFinite(bc)||!Number.isFinite(ca))break;const sign=Math.sign(area),inside=sign*ab>=0&&sign*bc>=0&&sign*ca>=0;if(!inside){if(Math.min(segmentDistance(a,b,sx,sy),segmentDistance(b,c,sx,sy),segmentDistance(c,a,sx,sy))<=1)break;continue;}if(other.texture||other.paint.opacity!==1)break;for(let i=0;i<3;i++){const point=previewOriginalVertex(other,i);if(point&&point.every((v,k)=>v===candidate.point[k]))return [...candidate.point] as Point;}break;
  }
 }
}
type Frame = {
  view: { meshes: IfcTriangleMesh[]; center: Point; radius: number; textures?: ReadonlyMap<IfcTriangleMesh, ViewTexture>; meshBounds?: ReadonlyMap<IfcTriangleMesh, MeshBounds> };
  camera: Camera;
  section?: SectionPlane;
  wireframe?: boolean;
  surfaceEdges?: boolean;
  retainSourceVertices?: boolean;
  width: number;
  height: number;
  pixelRatio: number;
  selected: string;
  pickIndex?: PreviewPickIndex;
  identify: (mesh: IfcTriangleMesh) => string | undefined;
};

const defaultPaint: FacePaint = { fill: "#78b3c9", opacity: 1 };
const batch = 256;
const depthOrder = (left: PreviewFace, right: PreviewFace) => left.depth - right.depth;

function projectedBounds(bounds: MeshBounds, project: (point: Point) => Point) {
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  for (const x of [bounds.min[0], bounds.max[0]]) {
    for (const y of [bounds.min[1], bounds.max[1]]) {
      for (const z of [bounds.min[2], bounds.max[2]]) {
        const [screenX, screenY] = project([x, y, z]);
        left = Math.min(left, screenX); right = Math.max(right, screenX);
        top = Math.min(top, screenY); bottom = Math.max(bottom, screenY);
      }
    }
  }
  return { left, top, right, bottom };
}

/** 🪟 Test the orthographic screen extent of a mesh before projecting its vertices. */
export function projectedBoundsVisible(bounds: MeshBounds, project: (point: Point) => Point, width: number, height: number, margin: number): boolean {
  return !boundsOutsideViewport(projectedBounds(bounds, project), width, height, margin);
}

function boundsOutsideViewport({ left, top, right, bottom }: ReturnType<typeof projectedBounds>, width: number, height: number, margin: number): boolean {
  return right < -margin || bottom < -margin || left > width + margin || top > height + margin;
}

function paintColour(rgba: MeshColour, colors: Map<MeshColour, FacePaint>): FacePaint {
  const cached = colors.get(rgba);
  if (cached) return cached;
  if (rgba.length !== 4 || rgba.some(channel => !Number.isFinite(channel) || channel < 0 || channel > 1)) return defaultPaint;
  const [red, green, blue, opacity] = rgba;
  const paint = { fill: `rgb(${Math.round(red * 255)} ${Math.round(green * 255)} ${Math.round(blue * 255)})`, opacity };
  colors.set(rgba, paint);
  return paint;
}

/** 🖼️ Map the original texels exactly onto an orthographically projected triangle. */
const repeatPatterns=new WeakMap<ViewTexture,WeakMap<CanvasRenderingContext2D,CanvasPattern>>();
function repeatPattern(context:CanvasRenderingContext2D,texture:ViewTexture):CanvasPattern|undefined {
 let contexts=repeatPatterns.get(texture);
 if(!contexts){contexts=new WeakMap();repeatPatterns.set(texture,contexts);}
 const existing=contexts.get(context);
 if(existing)return existing;
 const pattern=context.createPattern(texture.image,"repeat");
 if(pattern){contexts.set(context,pattern);return pattern;}
}
export function paintTexture(context: CanvasRenderingContext2D, points: [Point, Point, Point], texture: ViewTexture, offset: number, uv?: [Texel, Texel, Texel]): boolean {
  const [a, b, c] = points;
  const [u0, v0] = uv?.[0] ?? texture.corners[offset]!;
  const [u1, v1] = uv?.[1] ?? texture.corners[offset + 1]!;
  const [u2, v2] = uv?.[2] ?? texture.corners[offset + 2]!;
  const du1 = u1 - u0, dv1 = v1 - v0, du2 = u2 - u0, dv2 = v2 - v0;
  const determinant = du1 * dv2 - du2 * dv1;
  if (Math.abs(determinant) < 1e-10) return false;
  const dx1 = b[0] - a[0], dx2 = c[0] - a[0], dy1 = b[1] - a[1], dy2 = c[1] - a[1];
  const x = (dx1 * dv2 - dx2 * dv1) / determinant, y = (dy1 * dv2 - dy2 * dv1) / determinant;
  const s = (dx2 * du1 - dx1 * du2) / determinant, t = (dy2 * du1 - dy1 * du2) / determinant;
  const offsetX=a[0]-x*u0-s*v0,offsetY=a[1]-y*u0-t*v0;
  if(![x,y,s,t,offsetX,offsetY].every(Number.isFinite))return false;
  const pattern=texture.repeatBoth?repeatPattern(context,texture):undefined;
  if(texture.repeatBoth&&!pattern)return false;
  context.save();
  context.clip();
  context.setTransform(x,y,s,t,offsetX,offsetY);
  context.imageSmoothingEnabled = false;
  if(texture.mixed){
    try{
      return paintMixedRepeatAtlas(context,texture.mixed,{minU:Math.min(u0,u1,u2),maxU:Math.max(u0,u1,u2),minV:Math.min(v0,v1,v2),maxV:Math.max(v0,v1,v2)});
    }finally{context.restore();}
  }
  if(pattern){
    const lowU=Math.min(u0,u1,u2),lowV=Math.min(v0,v1,v2);
    context.fillStyle=pattern;
    context.fillRect(lowU,lowV,Math.max(u0,u1,u2)-lowU,Math.max(v0,v1,v2)-lowV);
  }else context.drawImage(texture.image,0,0);
  context.restore();
  return true;
}

/** 🧰 Stably merge projected-face runs without an uninterruptible full-scene sort. */
function* sortFaces(faces: PreviewFace[]): Generator<number, PreviewFace[]> {
  let source = faces;
  let destination = new Array<PreviewFace>(faces.length);
  for (let start = 0; start < faces.length; start += batch) {
    const ordered = source.slice(start, start + batch).sort(depthOrder);
    for (let index = 0; index < ordered.length; index++) source[start + index] = ordered[index]!;
    yield 1 / 3;
  }
  const passes = Math.ceil(Math.log2(faces.length / batch));
  for (let pass = 0, stride = batch; stride < faces.length; pass++, stride *= 2) {
    for (let start = 0; start < faces.length; start += stride * 2) {
      const middle = Math.min(start + stride, faces.length);
      const end = Math.min(middle + stride, faces.length);
      let left = start, right = middle;
      for (let index = start; index < end; index++) {
        const takeLeft = right === end || (left < middle && depthOrder(source[left]!, source[right]!) <= 0);
        destination[index] = source[takeLeft ? left++ : right++]!;
        if (index % batch === batch - 1) yield (1 + (pass + (index + 1) / faces.length) / passes) / 3;
      }
    }
    [source, destination] = [destination, source];
  }
  return source;
}

/** 🧭 Invert the viewport's orthographic projection at a surface's interpolated depth. */
export function previewProjection(frame: Pick<Frame, "camera" | "width" | "height"> & { view: Pick<Frame["view"], "center" | "radius"> }) {
  const { camera, width, height, view: { center, radius } } = frame;
  const shortSide = Math.min(width, height);
  const scale = shortSide * 0.35 * camera.zoom;
  const originX = width / 2 + camera.panX * shortSide;
  const originY = height / 2 + camera.panY * shortSide;
  const cosYaw = Math.cos(camera.yaw), sinYaw = Math.sin(camera.yaw);
  const cosPitch = Math.cos(camera.pitch), sinPitch = Math.sin(camera.pitch);
  const project = ([worldX, worldY, worldZ]: Point): Point => {
    const x = (worldX - center[0]) / radius;
    const y = (worldY - center[1]) / radius;
    const z = (worldZ - center[2]) / radius;
    const horizontal = cosYaw * x - sinYaw * y;
    const depth = sinYaw * x + cosYaw * y;
    return [originX + horizontal * scale, originY - (cosPitch * z - sinPitch * depth) * scale, sinPitch * z + cosPitch * depth];
  };
  const unproject = (x: number, y: number, depth: number): Point => {
    const horizontal = (x - originX) / scale;
    const vertical = (originY - y) / scale;
    const rotated = cosPitch * depth - sinPitch * vertical;
    return [
      center[0] + (cosYaw * horizontal + sinYaw * rotated) * radius,
      center[1] + (cosYaw * rotated - sinYaw * horizontal) * radius,
      center[2] + (cosPitch * vertical + sinPitch * depth) * radius,
    ];
  };
  return { project, unproject };
}

/** 🔎 Bound wheel and fitted view zoom to the same usable range. */
export function clampPreviewZoom(zoom: number): number {
  return Math.max(0.1, Math.min(20, zoom));
}

/** 🎯 Center fitted world bounds while preserving the camera orientation and visible scene. */
export function focusPreviewBounds(
  view: Pick<Frame["view"], "center" | "radius">, camera: Camera, bounds: MeshBounds, width: number, height: number,
): Camera | undefined {
  const shortSide = Math.min(width, height);
  if (!(shortSide > 0) || !Number.isFinite(shortSide)) return;
  const base = { ...camera, zoom: 1, panX: 0, panY: 0 };
  const { project } = previewProjection({ view, camera: base, width, height });
  const { left, top, right, bottom } = projectedBounds(bounds, project);
  if (![left, top, right, bottom].every(Number.isFinite)) return;
  const zoom = clampPreviewZoom(Math.min(width * 0.8 / (right - left), height * 0.8 / (bottom - top)));
  const panX = (width / 2 - (left / 2 + right / 2)) * zoom / shortSide;
  const panY = (height / 2 - (top / 2 + bottom / 2)) * zoom / shortSide;
  return { ...camera, zoom, panX, panY };
}

/** 📐 Draw world-space measurement points and a screen-space keyboard reticle. */
export function drawMeasurement(context: CanvasRenderingContext2D, frame: Frame, project: (point: Point) => Point, points: readonly Point[]): void {
  const { width, height, pixelRatio } = frame;
  const x = width / 2, y = height / 2, arm = 6 * pixelRatio;
  context.save();
  context.lineWidth = 2 * pixelRatio;
  context.strokeStyle = "#13243a";
  const reticle = () => {
    context.beginPath();
    context.moveTo(x - arm, y);
    context.lineTo(x + arm, y);
    context.moveTo(x, y - arm);
    context.lineTo(x, y + arm);
    context.stroke();
  };
  reticle();
  context.lineWidth = pixelRatio;
  context.strokeStyle = "#f4f9ff";
  reticle();
  const projected = points.map(project);
  if (projected.length === 2) {
    const [first, second] = projected;
    context.beginPath();
    context.moveTo(first![0], first![1]);
    context.lineTo(second![0], second![1]);
    context.lineWidth = 2 * pixelRatio;
    context.strokeStyle = "#ffd784";
    context.stroke();
  }
  for (const point of projected) {
    context.beginPath();
    context.arc(point[0], point[1], 4 * pixelRatio, 0, Math.PI * 2);
    context.fillStyle = "#ffd784";
    context.strokeStyle = "#13243a";
    context.fill();
    context.stroke();
  }
  context.restore();
}

/** 🎨 Prepare all faces and paint in stable depth order, with bounded work between yields. */
export function* drawPreview(context: CanvasRenderingContext2D, frame: Frame, interruptible: boolean, project = previewProjection(frame).project, intermediate?: (faces: PreviewFace[]) => Generator<number, void>): Generator<number, PreviewFace[]> {
  const { pixelRatio, identify, pickIndex, section, width, height, wireframe, retainSourceVertices, view: { meshes, textures, meshBounds } } = frame;
  const units = meshes.reduce((count, mesh) => count + mesh.positions.length + mesh.indices.length / 3, 0);
  const colors = new Map<MeshColour, FacePaint>();
  let projected = 0;
  let faces: PreviewFace[] = [];
  const margin = Math.max(1, context.miterLimit) * pixelRatio;
  const paintMargin = 2 * margin + 2;
  const paintRight = width + paintMargin, paintBottom = height + paintMargin;
  for (const mesh of meshes) {
    const bounds = meshBounds?.get(mesh);
    const screen = bounds && projectedBounds(bounds, project);
    if (screen && boundsOutsideViewport(screen, width, height, margin)) {
      const prior = projected;
      projected += mesh.positions.length + mesh.indices.length / 3;
      if (Math.floor(prior / batch) < Math.floor(projected / batch)) yield projected / units / 3;
      continue;
    }
    const vertices: Point[] = [];
    const crossesMargin = !screen || screen.left < -paintMargin || screen.top < -paintMargin || screen.right > paintRight || screen.bottom > paintBottom;
    const edgeMasks = crossesMargin && !section && !retainSourceVertices ? new Uint8Array(mesh.positions.length) : undefined;
    for (const point of mesh.positions) {
      const projectedPoint = project(point);
      if (edgeMasks) {
        const [x, y] = projectedPoint;
        const horizontal = x < -paintMargin ? 1 : x > paintRight ? 2 : 0;
        const vertical = y < -paintMargin ? 4 : y > paintBottom ? 8 : 0;
        edgeMasks[vertices.length] = horizontal | vertical;
      }
      vertices.push(projectedPoint);
      if (++projected % batch === 0) yield projected / units / 3;
    }
    const target = identify(mesh);
    const mappedTexture = wireframe ? undefined : textures?.get(mesh);
    const paint = mesh.rgba ? paintColour(mesh.rgba, colors) : defaultPaint;
    const faceColours = mesh.faceRgba?.length === mesh.indices.length / 3 ? mesh.faceRgba : undefined;
    for (let index = 0; index < mesh.indices.length; index += 3) {
      const ia = mesh.indices[index]!, ib = mesh.indices[index + 1]!, ic = mesh.indices[index + 2]!;
      if (edgeMasks && (edgeMasks[ia]! & edgeMasks[ib]! & edgeMasks[ic]!) !== 0) {
        if (++projected % batch === 0) yield projected / units / 3;
        continue;
      }
      const a = vertices[ia]!, b = vertices[ib]!, c = vertices[ic]!;
      const texture = textureFaceVisible(mappedTexture?.surfaceSide,a,b,c)?mappedTexture:undefined;
      const rgba = faceColours?.[index / 3];
      const facePaint = rgba ? paintColour(rgba, colors) : paint;
      if (!section) {const face:PreviewFace={ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index };if(retainSourceVertices)rememberOriginal(face,mesh,57);faces.push(face);}
      else {
        const source = [mesh.positions[mesh.indices[index]!]!, mesh.positions[mesh.indices[index + 1]!]!, mesh.positions[mesh.indices[index + 2]!]!] as [Point, Point, Point];
        const prepared = texture ? clipSectionTriangle(source, section) : prepareSectionTriangle(source, section);
        if (prepared === "retained") {const face:PreviewFace={ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index, uv: undefined };if(retainSourceVertices)rememberOriginal(face,mesh,57);faces.push(face);}
        if (typeof prepared !== "string") for (const clipped of prepared) {
          const points = clipped.map(vertex => project(vertex.position)) as [Point, Point, Point];
          const uv = texture ? clipped.map(vertex => [0, 1].map(axis => vertex.barycentric.reduce((sum, weight, corner) => sum + weight * texture.corners[index + corner]![axis]!, 0)) as Texel) as [Texel, Texel, Texel] : undefined;
          const face:PreviewFace={ points, paint: facePaint, target, depth: points[0][2] + points[1][2] + points[2][2], texture, cornerOffset: index, uv };if(retainSourceVertices)rememberOriginal(face,mesh,originalCorners(clipped,source));faces.push(face);
        }
      }
      if (++projected % batch === 0) yield projected / units / 3;
    }
  }
  if (interruptible) faces = yield* sortFaces(faces);
  else faces.sort(depthOrder);
  if(intermediate) yield* intermediate(faces);
  return yield* paintPreviewFaces(context, faces, frame, pickIndex);
}

/** 🎨 Repaint an unchanged projection and depth order for selection and view overlays. */
export function* paintPreviewFaces(
  context: CanvasRenderingContext2D,
  faces: PreviewFace[],
  { pixelRatio, selected, wireframe, surfaceEdges }: Pick<Frame, "pixelRatio" | "selected" | "wireframe" | "surfaceEdges">,
  pickIndex?: PreviewPickIndex,
): Generator<number, PreviewFace[]> {
  if(yield* paintTiledRepeatPreview(context,faces,{pixelRatio,selected,wireframe,surfaceEdges},pickIndex))return faces;
  const stroke = wireframe ? "#8eaebd" : "#213b4d";
  context.strokeStyle = stroke;
  context.lineWidth = pixelRatio;
  let active: FacePaint | undefined;
  let outlined = false;
  let painted = 0;
  for (const { points, paint, target, texture, cornerOffset, uv } of faces) {
    const [a, b, c] = points;
    if (active !== paint) {
      context.fillStyle = paint.fill;
      context.globalAlpha = paint.opacity;
      active = paint;
    }
    const highlight = target === selected;
    if (highlight !== outlined) {
      context.strokeStyle = highlight ? "#ffd784" : stroke;
      context.lineWidth = pixelRatio * (highlight ? 2 : 1);
      outlined = highlight;
    }
    context.beginPath();
    context.moveTo(a[0], a[1]);
    context.lineTo(b[0], b[1]);
    context.lineTo(c[0], c[1]);
    context.closePath();
    if (!wireframe && (!texture || !paintTexture(context, points, texture, cornerOffset, uv))) context.fill();
    if (wireframe || surfaceEdges !== false) context.stroke();
    else if (highlight && paint.opacity > 0) {
      context.save();
      context.globalAlpha = paint.opacity * 0.3;
      context.fillStyle = "#ffd784";
      context.fill();
      context.restore();
    }
    if (paint.opacity > 0) pickIndex?.add(painted, points);
    if (++painted % batch === 0) yield (2 + painted / faces.length) / 3;
  }
  context.globalAlpha = 1;
  return faces;
}

export type ReferenceGridTarget={id:string;start:Point;end:Point};

/** 📐 Find the nearest projected grid segment within the pointer tolerance. */
export function pickReferenceGrid(targets:readonly ReferenceGridTarget[],x:number,y:number,tolerance:number):string|undefined {
 let nearest=tolerance*tolerance,id:string|undefined,ambiguous=false;
 for(const {id:target,start,end} of targets){
  const u=end[0]-start[0],v=end[1]-start[1],length=u*u+v*v;
  if(!(length>0)||!Number.isFinite(length))continue;
  const dx=x-start[0],dy=y-start[1];
  const fraction=Math.min(1,Math.max(0,(dx*u+dy*v)/length));
  const distance=(dx-fraction*u)**2+(dy-fraction*v)**2;
  if(distance<nearest){nearest=distance;id=target;ambiguous=false;}
  else if(distance===nearest&&id!==target)ambiguous=true;
 }
 return ambiguous?undefined:id;
}

type ReferenceGridLabel={text:string;x:number;y:number;left:number;right:number;top:number;bottom:number};

/** 🏷️ Places one authored tag outside an exposed endpoint while keeping boxes apart. */
export function placeReferenceGridLabel(text:string,start:Point,end:Point,textWidth:number,viewportWidth:number,viewportHeight:number,pixelRatio:number,occupied:readonly ReferenceGridLabel[]):ReferenceGridLabel|undefined{
 const dx=end[0]-start[0],dy=end[1]-start[1],length=Math.hypot(dx,dy),halfWidth=textWidth/2+3*pixelRatio,halfHeight=8*pixelRatio;
 if(!(length>=10*pixelRatio)||!Number.isFinite(length)||!(textWidth>0)||textWidth>160*pixelRatio)return;
 const ux=dx/length,uy=dy/length,distance=Math.abs(ux)*halfWidth+Math.abs(uy)*halfHeight+5*pixelRatio;
 const marginX=halfWidth+2*pixelRatio,marginY=halfHeight+2*pixelRatio;
 const position=(x:number,y:number):ReferenceGridLabel|undefined=>{
  const left=x-halfWidth,right=x+halfWidth,top=y-halfHeight,bottom=y+halfHeight;
  if(x<marginX||y<marginY||x>viewportWidth-marginX||y>viewportHeight-marginY)return;
  if(occupied.some(box=>left<box.right&&right>box.left&&top<box.bottom&&bottom>box.top))return;
  return {text,x,y,left,right,top,bottom};
 };
 const outside=position(start[0]-ux*distance,start[1]-uy*distance)??position(end[0]+ux*distance,end[1]+uy*distance);
 if(outside)return outside;
 let near=0,far=1;
 for(const [origin,delta,low,high] of [[start[0],dx,marginX,viewportWidth-marginX],[start[1],dy,marginY,viewportHeight-marginY]] as const){
  if(high<=low)return;
  if(!delta){if(origin<low||origin>high)return;continue;}
  const a=(low-origin)/delta,b=(high-origin)/delta;
  near=Math.max(near,Math.min(a,b));far=Math.min(far,Math.max(a,b));
 }
 if((far-near)*length<10*pixelRatio)return;
 const pad=Math.min((far-near)/2,4*pixelRatio/length),first=near+pad,last=far-pad;
 return position(start[0]+dx*first,start[1]+dy*first)??position(start[0]+dx*last,start[1]+dy*last);
}


export type ReferenceGridMeasureTarget=ReferenceGridTarget&{world:readonly [Point,Point]};

/** 📐 Projects a pointer onto a visible authored grid segment and resolves it in model metres. */
export function measureReferenceGrid(targets:readonly ReferenceGridMeasureTarget[],x:number,y:number,tolerance:number):Point|undefined{
 let nearest=tolerance*tolerance,chosen:Point|undefined,ambiguous=false;
 for(const {start,end,world} of targets){
  const u=end[0]-start[0],v=end[1]-start[1],length=u*u+v*v;
  if(!(length>0)||!Number.isFinite(length))continue;
  const dx=x-start[0],dy=y-start[1];
  const fraction=Math.min(1,Math.max(0,(dx*u+dy*v)/length));
  const distance=(dx-fraction*u)**2+(dy-fraction*v)**2;
  if(!(distance<=nearest))continue;
  const nearStart=Math.hypot(dx,dy),nearEnd=Math.hypot(x-end[0],y-end[1]),snap=tolerance/2;
  const ratio=nearStart<=snap&&nearStart<=nearEnd?0:nearEnd<=snap?1:fraction;
  const point=world[0].map((value,axis)=>value*(1-ratio)+world[1][axis]!*ratio) as Point;
  if(!point.every(Number.isFinite))continue;
  if(distance<nearest||!chosen){nearest=distance;chosen=point;ambiguous=false;}
  else if(point.some((value,axis)=>Math.abs(value-chosen![axis]!)>Math.max(1e-8,4*Number.EPSILON*Math.abs(value))))ambiguous=true;
 }
 return ambiguous?undefined:chosen;
}

