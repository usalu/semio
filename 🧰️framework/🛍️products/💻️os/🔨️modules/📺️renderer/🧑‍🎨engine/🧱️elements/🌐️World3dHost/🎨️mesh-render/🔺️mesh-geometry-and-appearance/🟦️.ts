/** 🔺️ Mesh geometry and appearance: the buffer geometry of a mesh, the vertex pick data, the world surface material and appearance, the mesh visuals and the edge, face and vertex overlay geometry. */
import { BufferAttribute, BufferGeometry, EdgesGeometry, MeshStandardMaterial, type Material, Texture, ClampToEdgeWrapping, RepeatWrapping, MirroredRepeatWrapping, NearestFilter, LinearFilter, NearestMipmapNearestFilter, LinearMipmapNearestFilter, NearestMipmapLinearFilter, LinearMipmapLinearFilter, TextureLoader, SRGBColorSpace, NoColorSpace } from "@semio-tech/ui-react";
import { type WorldMeshAttribute, type WorldMeshData, type WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";
import { surfaceAttributes, surfaceSample, surfaceTuple } from "../🧱️mesh-parsing-and-residency/🟦️.ts";
import { sameWorldMeshGeometry } from "../📦️mesh-body/🟦️.ts";
import { WORLD_IMAGE_STORE, type WorldImageSource, type WorldImageTextures, type WorldTextureLease } from "../🖼️image-store/🟦️.ts";
import { WORLD_EXTENSION_TEXTURE_SLOTS, WORLD_MATERIAL_MAP_LIMIT, WORLD_TEXTURE_ROLES, WORLD_TEXTURE_SLOTS, WORLD_STROKE_TEXTURE_SLOTS, bindWorldStrokeTexture, worldStrokeMaterial, worldSurfaceMaterial, worldTextureSet } from "../🧶️surface-material/🟦️.ts";
import { splitWorldBlendedGroups, WORLD_SURFACE_DEPTH_OFFSET } from "../🪟️surface-look/🟦️.ts";

import { bindWorldSkinInfluences } from "../../🎞️rig/🦴️pose/🦵️influences/🟦️.ts";
import { bindWorldComponentVertices } from "../../🧱️instance-layers/🧬️component-preview/🟦️.ts";

//#region 🔖️World3dHost
//#region WorldSceneParsing
const everyFinite = (values: ArrayLike<number>): boolean => {
  for (let index = 0; index < values.length; index += 1) if (!Number.isFinite(values[index]!)) return false;
  return true;
};

const everyIndex = (values: ArrayLike<number>, count: number): boolean => {
  for (let index = 0; index < values.length; index += 1) {
    const value = values[index]!;
    if (!(value >= 0 && value < count && (value | 0) === value)) return false;
  }
  return true;
};

/** 🧺️ `buffer` as `Float32Array` in the draw order: untouched for a typed indexed body, gathered per corner for an expanded one. */
function ordered(buffer: ArrayLike<number>, width: number, order: ArrayLike<number> | null): Float32Array {
  if (!order) return buffer instanceof Float32Array ? buffer : Float32Array.from(buffer);
  const values = new Float32Array(order.length * width);
  for (let corner = 0; corner < order.length; corner += 1) {
    const source = order[corner]! * width;
    for (let axis = 0; axis < width; axis += 1) values[corner * width + axis] = buffer[source + axis]!;
  }
  return values;
}

/** 🎨️ Builds authored draw samples while retaining triangle order and original picking identities. Typed buffers are
 * handed to the GPU as they are; only a body with per-corner or per-face attributes is expanded. */
export function geometryFromMesh(mesh: WorldMeshData) {
  const mode = mesh.mode ?? "triangles";
  const stride = mode === "lines" ? 2 : mode === "points" ? 1 : 3;
  const vertexCount = mesh.positions.length / 3;
  if (mesh.positions.length % 3 || mesh.indices.length % stride || !everyFinite(mesh.positions) || !everyIndex(mesh.indices, vertexCount)) throw new Error("surface mesh has invalid positions or triangle indices");
  const normal = surfaceAttributes(mesh,"normal")[0]?.[1];
  const color = surfaceAttributes(mesh,"color")[0]?.[1];
  const tangent=mesh.attributes?.tangent;
  const uv = surfaceAttributes(mesh,"uv");
  const channels = [normal,color,tangent,...uv.map(([,attribute])=>attribute)].filter((value):value is WorldMeshAttribute=>Boolean(value));
  for(const attribute of channels){
    const count=attribute.domain === "vertex" ? vertexCount : attribute.domain === "face" ? mesh.indices.length/3 : mesh.indices.length;
    if(!["vertex","corner","face"].includes(attribute.domain)||(attribute.indices?.length ?? attribute.values.length)!==count||attribute.indices?.some(index=>!Number.isInteger(index)||index<0||index>=attribute.values.length))throw new Error("surface attribute cardinality differs from its domain");
  }
  const geometry = new BufferGeometry();
  if (mode !== "triangles") geometry.userData.world3dAuthoredStroke = true;
  const expanded = channels.some(attribute=>attribute.domain !== "vertex");
  const order = expanded ? mesh.indices : null;
  const corners = expanded ? mesh.indices.length : vertexCount;
  geometry.setAttribute("position",new BufferAttribute(ordered(mesh.positions,3,order),3));
  if (mesh.vertexIds?.length === vertexCount) bindWorldComponentVertices(geometry, expanded ? Array.from(mesh.indices, index => mesh.vertexIds![index]!) : mesh.vertexIds);
  if (!expanded && mesh.indices.length) geometry.setIndex(mesh.indices instanceof Uint32Array ? new BufferAttribute(mesh.indices,1) : [...mesh.indices]);
  const channel = (name:string,buffer:ArrayLike<number>,width:number)=>{
    if (buffer.length !== vertexCount*width) throw new Error(`${name} buffer cardinality differs from the vertex count`);
    return new BufferAttribute(ordered(buffer,width,order),width);
  };
  const bind = (name:string,attribute:WorldMeshAttribute|undefined,width:number,fallback:ArrayLike<number>|undefined)=>{
    if (attribute) {
      const values=new Float32Array(corners*width);
      for(let index=0;index<corners;index++){
        const value=expanded ? surfaceSample(attribute,mesh,index) : attribute.values[attribute.indices?.[index] ?? index];
        const tuple=surfaceTuple(value,width,name);if(name === "normal" && tuple.every(value=>value === 0))throw new Error("surface normal cannot be zero");values.set(tuple,index*width);
      }
      geometry.setAttribute(name,new BufferAttribute(values,width));
    } else if (fallback?.length) geometry.setAttribute(name,channel(name,fallback,width));
  };
  try {
    bind("normal",normal,3,mesh.normals);
    bind("color",color,4,mesh.colors);
    bind("tangent",tangent,4,mesh.tangents);
    if(tangent){const values=geometry.getAttribute("tangent");for(let i=0;i<values.count;i++){if(values.getW(i)!==1 && values.getW(i)!==-1 || values.getX(i)===0 && values.getY(i)===0 && values.getZ(i)===0)throw new Error("surface tangent requires a nonzero direction and signed handedness");}}
    if (uv.length) uv.forEach(([name,attribute],index)=>{const declared=/^uv(\d+)?$/.exec(name);const set=declared ? Number(declared[1] ?? 0) : index;bind(set ? `uv${set}` : "uv",attribute,2,undefined);});
    else {
      bind("uv",undefined,2,mesh.uvs);
      mesh.uvSets?.forEach((set,index)=>bind(`uv${index+1}`,undefined,2,set));
    }
    if (geometry.hasAttribute("uv") && !geometry.hasAttribute("uv1")) geometry.setAttribute("uv1",mesh.positions instanceof Float32Array ? geometry.getAttribute("uv") : geometry.getAttribute("uv").clone());
    bindWorldSkinInfluences(geometry, vertexCount, order, mesh.joints, mesh.weights);
    if (mesh.morphs?.length) {
      const still=new Float32Array(vertexCount*3);
      geometry.morphAttributes.position=mesh.morphs.map(morph=>channel("morph positions",morph.positions ?? still,3));
      if (mesh.morphs.some(morph=>morph.normals)) geometry.morphAttributes.normal=mesh.morphs.map(morph=>channel("morph normals",morph.normals ?? still,3));
      geometry.morphTargetsRelative=true;
    }
    if (mode === "triangles" && !geometry.hasAttribute("normal")) {
      if (mesh.positions instanceof Float32Array) geometry.userData.world3dFlat = true;
      geometry.computeVertexNormals();
    }
    return geometry;
  } catch(error) {geometry.dispose();throw error;}
}

export type VertexPickData = {
  readonly geometry: BufferGeometry;
  readonly vertexIds: readonly number[];
};

export function buildVertexPickData(mesh: WorldMeshData): VertexPickData | null {
  if (!mesh.vertexIds?.length) return null;
  const positions: number[] = [];
  const vertexIds: number[] = [];
  const emitted = new Set<number>();
  for (let index = 0; index < mesh.vertexIds.length; index += 1) {
    const id = mesh.vertexIds[index]!;
    if (id === 0xffff_ffff || emitted.has(id)) continue;
    emitted.add(id);
    vertexIds.push(id);
    positions.push(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
  }
  if (!positions.length) return null;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions), 3));
  bindWorldComponentVertices(geometry, vertexIds);
  return { geometry, vertexIds };
}

export type WorldMeshAppearance = {
  readonly textureOwner?: WorldImageTextures;
  readonly materials: Material[];
  readonly textures: Map<string, Texture>;
  readonly urls: Set<string>;
  readonly leases: WorldTextureLease[];
  readonly listeners: Set<()=>void>;
  pending: number;
  fault?: string;
  textureFault?: boolean;
  closed: boolean;
};


const SAMPLER_VALUES: Readonly<Record<string, readonly number[]>> = { wrapS: [33071, 33648, 10497], wrapT: [33071, 33648, 10497], magFilter: [9728, 9729], minFilter: [9728, 9729, 9984, 9985, 9986, 9987] };

/** 🖼️ The pictures a mesh may name, by record id (`image-{i}`). */
export type WorldImageSources = ReadonlyMap<string, WorldImageSource>;

const NO_IMAGES: WorldImageSources = new Map();

/** 🎨️ The materials a record draws with: its one `material` if it has one, else its named materials over the body's. */
export function worldMeshMaterials(record: WorldMeshRecord): Record<string, Record<string, unknown>> {
  if (record.material) return { [record.id]: record.material };
  return { ...record.data?.materials, ...record.materials };
}

/** 🔑️ The identity of every picture a record names, so a changed picture rebuilds only the appearance. */
export function worldMeshImageSignature(record: WorldMeshRecord, images: WorldImageSources): string {
  if (images.size === 0 || !record.data) return "";
  const keys: string[] = [];
  for (const material of Object.values(worldMeshMaterials(record))) for (const slot of WORLD_TEXTURE_SLOTS) {
    const image = images.get(material[slot] as string);
    if (image) keys.push(image.key);
    const fallback = images.get((material.textureFallbacks as Record<string, string> | undefined)?.[slot] ?? "");
    if (fallback) keys.push(fallback.key);
  }
  return keys.join("|");
}

function buildWorldMeshAppearance(record:WorldMeshRecord,geometry:BufferGeometry,images:WorldImageSources,store:WorldImageTextures,retryFailed:boolean):WorldMeshAppearance|null {
  const mesh=record.data!;const materials=worldMeshMaterials(record);
  const assignments=record.material ? undefined : surfaceAttributes(mesh,"material")[0]?.[1];
  if (!assignments && !Object.keys(materials).length) return null;
  const appearance:WorldMeshAppearance={textureOwner:store,materials:[],textures:new Map(),urls:new Set(),leases:[],listeners:new Set(),pending:0,closed:false};
  const names:string[]=[];
  const notify=()=>{for(const listener of appearance.listeners)listener();};
  const mode=mesh.mode ?? "triangles";
  const vertexColors=geometry.hasAttribute("color");
  try {
    geometry.clearGroups();
    const create=(name:string)=>{names.push(name);appearance.materials.push(mode === "triangles" ? Object.assign(worldSurfaceMaterial(name,materials[name]!,vertexColors),WORLD_SURFACE_DEPTH_OFFSET) : worldStrokeMaterial(name,materials[name]!,mode,vertexColors));};
    if (!assignments) {
      const name=Object.keys(materials)[0]!;
      create(name);
      geometry.addGroup(0,mesh.indices.length,0);
    } else for(let corner=0;corner<mesh.indices.length;corner+=3){
      const name=surfaceSample(assignments,mesh,corner);
      if (typeof name !== "string" || !materials[name]) throw new Error("face material references an unowned material");
      let index=names.indexOf(name);
      if(index<0){index=names.length;create(name);}
      const previous=geometry.groups.at(-1);
      if(previous?.materialIndex===index) previous.count+=3;
      else geometry.addGroup(corner,3,index);
    }
    const stroke = mode !== "triangles";
    for(const [index,name] of names.entries()){
      const source=materials[name]!;const material=appearance.materials[index]!;
      if (!stroke) {
        const surface = material as MeshStandardMaterial;
        if(geometry.userData.world3dFlat === true && "flatShading" in surface)surface.flatShading=true;
        if(!geometry.hasAttribute("tangent")){
          if(surface.normalScale)surface.normalScale.y*=-1;
          const coat=(surface as unknown as {clearcoatNormalScale?:{y:number}}).clearcoatNormalScale;if(coat)coat.y*=-1;
        }
      }
      const skip=(reason:string)=>{appearance.fault=reason;};
      let maps=0;
      for(const field of stroke ? WORLD_STROKE_TEXTURE_SLOTS : WORLD_TEXTURE_SLOTS){
        const id=source[field];if(id===undefined || id===null)continue;
        const [roles,srgb]=WORLD_TEXTURE_ROLES[field];
        const extension=(WORLD_EXTENSION_TEXTURE_SLOTS as readonly string[]).includes(field);
        if(source.unlit === true && field !== "baseColorTexture")continue;
        const owned=typeof id==="string" ? mesh.textures?.[id] : undefined;
        const shared=typeof id==="string" ? images.get(id) : undefined;
        const fallbackId=(source.textureFallbacks as Record<string,string>|undefined)?.[field];
        const fallback=fallbackId ? images.get(fallbackId) : undefined;
        const selected=shared ?? (!owned ? fallback : undefined);
        if(extension && (!owned && !selected || maps+roles.length>WORLD_MATERIAL_MAP_LIMIT))continue;
        if(!owned && !selected){skip(`${field} references an unowned texture`);continue;}
        const set=worldTextureSet(source.textureCoordinates,field);
        if(!geometry.hasAttribute(set ? `uv${set}` : "uv")){if(!extension)skip(`${field} references an absent UV set`);continue;}
        maps+=roles.length;
        const sampler=Object.fromEntries(Object.entries((source.textureSamplers as Record<string,Record<string,number>>|undefined)?.[field] ?? {}).filter(([member,value])=>SAMPLER_VALUES[member]?.includes(value))) as Record<string,number>;
        const transform=(source.textureTransforms as Record<string,{offset?:[number,number];rotation?:number;scale?:[number,number]}>|undefined)?.[field];
        const assign=(texture:Texture)=>{
          if (stroke) {
            bindWorldStrokeTexture(material, field, texture);
            return;
          }
          for(const role of roles){(material as unknown as Record<string,Texture>)[role]=texture;}
          material.needsUpdate=true;
        };
        if(owned){assign(legacyTexture(appearance,id as string,owned,srgb,set,sampler,notify));continue;}
        const lease=store.acquire(selected!,{srgb,channel:set,...sampler,...transform},retryFailed);
        appearance.leases.push(lease);
        appearance.pending++;
        lease.whenReady(fault=>{
          if(appearance.closed)return;
          const availableFallback=fallbackId ? images.get(fallbackId) : undefined;
          const alternativeSource=fault && selected!==availableFallback ? availableFallback : undefined;
          const finish=(selected:typeof lease, error?:string)=>{
            appearance.pending--;
            if(appearance.closed)return;
            if(error){appearance.fault=`texture ${id as string} could not be decoded`;appearance.textureFault=true;}
            else assign(selected.texture);
            notify();
          };
          if(!alternativeSource){finish(lease,fault);return;}
          const alternative=store.acquire(alternativeSource,{srgb,channel:set,...sampler,...transform},retryFailed);
          appearance.leases.push(alternative);
          alternative.whenReady(error=>finish(alternative,error));
        });
      }
    }
    return appearance;
  }catch(error){disposeWorldMeshAppearance(appearance);throw error;}
}

/** 📄️ A picture a body carries itself as a byte array. */
function legacyTexture(appearance:WorldMeshAppearance,id:string,owned:{readonly mime:string;readonly bytes:readonly number[]},srgb:boolean,set:number,sampler:Record<string,number>,notify:()=>void):Texture {
  const key=`${id}:${srgb ? "srgb" : "linear"}:${set}:${sampler.wrapS ?? 10497}:${sampler.wrapT ?? 10497}:${sampler.magFilter ?? 9729}:${sampler.minFilter ?? 9729}`;
  const held=appearance.textures.get(key);
  if(held)return held;
  if(!["image/png","image/jpeg","image/webp"].includes(owned.mime)||owned.bytes.length>16_000_000||owned.bytes.some(value=>!Number.isInteger(value)||value<0||value>255))throw new Error("surface texture requires bounded owned PNG, JPEG or WebP bytes");
  const texture=new Texture();texture.colorSpace=srgb ? SRGBColorSpace : NoColorSpace;texture.channel=set;texture.flipY=false;
  const wraps={33071:ClampToEdgeWrapping,33648:MirroredRepeatWrapping,10497:RepeatWrapping};const filters={9728:NearestFilter,9729:LinearFilter,9984:NearestMipmapNearestFilter,9985:LinearMipmapNearestFilter,9986:NearestMipmapLinearFilter,9987:LinearMipmapLinearFilter};
  texture.wrapS=wraps[(sampler.wrapS ?? 10497) as keyof typeof wraps];texture.wrapT=wraps[(sampler.wrapT ?? 10497) as keyof typeof wraps];texture.magFilter=filters[(sampler.magFilter ?? 9729) as 9728|9729];texture.minFilter=filters[(sampler.minFilter ?? 9729) as keyof typeof filters];appearance.textures.set(key,texture);
  appearance.textureOwner?.trackGpu?.(texture);
  if(typeof URL.createObjectURL==="function"){
    const url=URL.createObjectURL(new Blob([Uint8Array.from(owned.bytes)],{type:owned.mime}));appearance.urls.add(url);appearance.pending++;
    new TextureLoader().load(url,loaded=>{URL.revokeObjectURL(url);appearance.urls.delete(url);if(!appearance.closed){texture.image=loaded.image;texture.needsUpdate=true;appearance.pending--;notify();}loaded.dispose();},undefined,()=>{URL.revokeObjectURL(url);appearance.urls.delete(url);if(!appearance.closed){appearance.pending--;appearance.fault=`texture ${id} could not be decoded`;appearance.textureFault=true;notify();}});
  }
  return texture;
}

/** 🔁️ Hands the pictures that have arrived on `sources` to their drawn copies, which were made before. */
export function syncWorldSurfaceMaps(sources: readonly Material[], copies: readonly Material[]): void {
  const roles = Object.values(WORLD_TEXTURE_ROLES).flatMap(([names]) => names);
  copies.forEach((copy, index) => {
    const source = sources[index] as unknown as Record<string, unknown> | undefined;
    const target = copy as unknown as Record<string, unknown>;
    if (!source) return;
    for (const role of roles) if (source[role] && target[role] !== source[role]) {
      target[role] = source[role];
      copy.needsUpdate = true;
    }
  });
}

/** 📊️ How many texture loads of these visuals are done, counting shared pictures and pictures a body carries. */
export function worldTextureProgress(visuals: Iterable<Pick<MeshVisuals, "appearance">>): { readonly done: number; readonly total: number } {
  let total = 0, pending = 0;
  for (const { appearance } of visuals) {
    if (!appearance || appearance.closed) continue;
    total += appearance.leases.length + appearance.textures.size;
    pending += appearance.pending;
  }
  return { done: Math.max(total - pending, 0), total };
}

/** 🔔️ Asks for a frame whenever a picture of the appearance arrives; surfaces draw on demand. Returns the unsubscribe. */
export function worldAppearanceRedraw(appearance: WorldMeshAppearance | null, redraw: () => void): () => void {
  if (!appearance) return () => {};
  appearance.listeners.add(redraw);
  redraw();
  return () => void appearance.listeners.delete(redraw);
}

export function disposeWorldMeshAppearance(appearance:WorldMeshAppearance):void {
  if(appearance.closed)return;appearance.closed=true;for(const listener of appearance.listeners)listener();appearance.listeners.clear();
  for(const material of appearance.materials)material.dispose();
  for(const texture of appearance.textures.values()){appearance.textureOwner?.untrackGpu?.(texture);texture.dispose();}
  for(const lease of appearance.leases)lease.release();
  for(const url of appearance.urls)URL.revokeObjectURL(url);appearance.urls.clear();
}

/** 🧊️ The vertex buffers of one body, shared by every visual that draws the same ones; outlines and pick dots are built when first shown. */
type WorldGeometryLease = { readonly geometry: BufferGeometry; readonly edge: BufferGeometry | null; refs: number; border?: EdgesGeometry; vertexPick?: VertexPickData | null };

/** 🧊️ One existing mesh visual lease owns every draw buffer, material and decoded texture. */
export type MeshVisuals = { readonly record:WorldMeshRecord;readonly geometry:BufferGeometry|null;readonly border:EdgesGeometry|null;readonly vertexPick:VertexPickData|null;readonly edge:BufferGeometry|null;readonly appearance:WorldMeshAppearance|null;readonly fault?:string;readonly images?:string;closed:boolean; };

const LEASES = new WeakMap<MeshVisuals, WorldGeometryLease>();

/** 🚫️ The visuals of a record that draws nothing: no body yet, or one that failed. */
export function emptyMeshVisuals(record: WorldMeshRecord, fault?: string): MeshVisuals {
  return { record, geometry: null, border: null, vertexPick: null, edge: null, appearance: null, fault, closed: false };
}

/** 📐️ The least angle between two faces of an authored surface that its outline draws, so a selection marks the shape without covering the material in triangle edges. */
const AUTHORED_CREASE_DEGREES = 30;

/** 🧊️ Builds authored visuals at the existing retained record boundary. `previous` hands over its vertex buffers when the body's are unchanged. */
export function buildMeshVisuals(record:WorldMeshRecord,images:WorldImageSources=NO_IMAGES,previous?:MeshVisuals,store:WorldImageTextures=WORLD_IMAGE_STORE,retryFailed=false):MeshVisuals {
  const data=record.data;
  if(!data)return emptyMeshVisuals(record);
  const held=previous && !previous.closed && sameWorldMeshGeometry(previous.record.data,data) ? LEASES.get(previous) : undefined;
  const lease:WorldGeometryLease=held ?? { geometry: geometryFromMesh(data), edge: null, refs: 0 };
  let appearance:WorldMeshAppearance|null=null;
  try {
    if(!held){
      if(data.heatmap)lease.geometry.userData.world3dHeatmap=true;
      (lease as { edge: BufferGeometry | null }).edge=buildEdgeGeometry(data);
    }
  } catch(error){if(!held){lease.geometry.dispose();lease.edge?.dispose();}throw error;}
  let fault:string|undefined;
  try {
    appearance=buildWorldMeshAppearance(record,lease.geometry,images,store,retryFailed);
  } catch(error){fault=error instanceof Error ? error.message : String(error);}
  if(!appearance && (data.mode ?? "triangles") === "triangles"){lease.geometry.clearGroups();splitWorldBlendedGroups(lease.geometry);}
  lease.refs+=1;
  const visuals:MeshVisuals={
    record,geometry:lease.geometry,edge:lease.edge,appearance,fault,images:worldMeshImageSignature(record,images),closed:false,
    get border(){ if(visuals.closed)return null; return (lease.border ??= new EdgesGeometry(lease.geometry,appearance?AUTHORED_CREASE_DEGREES:undefined)); },
    get vertexPick(){ if(visuals.closed)return null; return lease.vertexPick === undefined ? (lease.vertexPick = buildVertexPickData(data)) : lease.vertexPick; },
  };
  LEASES.set(visuals,lease);
  return visuals;
}

/** 🧹️ Retires each visual-owned resource exactly once; loader-shared GLB assets remain owned by their loader. */
export function disposeMeshVisuals(visuals:MeshVisuals):void {
  if(visuals.closed)return;visuals.closed=true;
  if(visuals.appearance)disposeWorldMeshAppearance(visuals.appearance);
  const lease=LEASES.get(visuals);
  if(!lease || --lease.refs > 0)return;
  lease.geometry.dispose();lease.border?.dispose();lease.vertexPick?.geometry.dispose();lease.edge?.dispose();
}

function buildEdgeGeometry(mesh: WorldMeshData): BufferGeometry | null {
  if (!mesh.edgePositions?.length) return null;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(mesh.edgePositions), 3));
  bindWorldComponentVertices(geometry, mesh.edgeVertexIds);
  return geometry;
}

/** 🧵️ Curve/centerline meshes have edge samples but no shaded triangles — pick/hover must treat them as whole instances. */
export function isCurveOnlyWorldMesh(mesh: Pick<WorldMeshData, "indices" | "edgePositions">): boolean {
  return Boolean(mesh.edgePositions?.length) && !(mesh.indices?.length > 0);
}

export function buildFaceOverlayGeometry(mesh: WorldMeshData, faceIds: ReadonlySet<number>): BufferGeometry | null {
  if (!mesh.faceIds?.length || !mesh.indices.length || faceIds.size === 0) return null;
  const positions: number[] = [];
  const normals: number[] = [];
  const vertices: number[] = [];
  for (let faceIndex = 0; faceIndex < mesh.faceIds.length; faceIndex += 1) {
    const faceId = mesh.faceIds[faceIndex]!;
    if (!faceIds.has(faceId)) continue;
    const i0 = mesh.indices[faceIndex * 3] ?? 0;
    const i1 = mesh.indices[faceIndex * 3 + 1] ?? 0;
    const i2 = mesh.indices[faceIndex * 3 + 2] ?? 0;
    for (const index of [i0, i1, i2]) {
      positions.push(mesh.positions[index * 3]!, mesh.positions[index * 3 + 1]!, mesh.positions[index * 3 + 2]!);
      if (mesh.vertexIds) vertices.push(mesh.vertexIds[index]!);
      normals.push(mesh.normals[index * 3]!, mesh.normals[index * 3 + 1]!, mesh.normals[index * 3 + 2]!);
    }
  }
  if (!positions.length) return null;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions), 3));
  geometry.setAttribute("normal", new BufferAttribute(new Float32Array(normals), 3));
  bindWorldComponentVertices(geometry, vertices);
  return geometry;
}

/** 🖱️➡️ Approximates a picked face's in-plane size from its triangles' local bounding box, dropping the
 * smallest axis (roughly the one aligned with the face normal for axis-aligned primitive faces) — good
 * enough to size a push/pull tool's footprint without needing a true tangent-plane projection. */
export function faceExtentFromMesh(mesh: WorldMeshData, faceId: number): readonly [number, number] | undefined {
  if (!mesh.faceIds?.length || !mesh.indices.length) return undefined;
  let minX = Infinity;
  let maxX = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  let minZ = Infinity;
  let maxZ = -Infinity;
  let found = false;
  for (let faceIndex = 0; faceIndex < mesh.faceIds.length; faceIndex += 1) {
    if (mesh.faceIds[faceIndex] !== faceId) continue;
    found = true;
    for (const corner of [0, 1, 2]) {
      const vertexIndex = mesh.indices[faceIndex * 3 + corner];
      if (vertexIndex == null) continue;
      const x = mesh.positions[vertexIndex * 3] ?? 0;
      const y = mesh.positions[vertexIndex * 3 + 1] ?? 0;
      const z = mesh.positions[vertexIndex * 3 + 2] ?? 0;
      minX = Math.min(minX, x);
      maxX = Math.max(maxX, x);
      minY = Math.min(minY, y);
      maxY = Math.max(maxY, y);
      minZ = Math.min(minZ, z);
      maxZ = Math.max(maxZ, z);
    }
  }
  if (!found) return undefined;
  const extents = [maxX - minX, maxY - minY, maxZ - minZ].sort((a, b) => b - a);
  return [extents[0] ?? 0.2, extents[1] ?? 0.2];
}

export function buildEdgeOverlayGeometry(mesh: WorldMeshData, edgeIds: ReadonlySet<number>): BufferGeometry | null {
  if (!mesh.edgeIds?.length || !mesh.edgePositions?.length || edgeIds.size === 0) return null;
  const positions: number[] = [];
  const vertices: number[] = [];
  for (let edgeIndex = 0; edgeIndex < mesh.edgeIds.length; edgeIndex += 1) {
    if (!edgeIds.has(mesh.edgeIds[edgeIndex]!)) continue;
    const base = edgeIndex * 6;
    if (mesh.edgeVertexIds) vertices.push(mesh.edgeVertexIds[edgeIndex * 2]!, mesh.edgeVertexIds[edgeIndex * 2 + 1]!);
    positions.push(mesh.edgePositions[base]!, mesh.edgePositions[base + 1]!, mesh.edgePositions[base + 2]!, mesh.edgePositions[base + 3]!, mesh.edgePositions[base + 4]!, mesh.edgePositions[base + 5]!);
  }
  if (!positions.length) return null;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions), 3));
  bindWorldComponentVertices(geometry, vertices);
  return geometry;
}

export function buildVertexOverlayGeometry(mesh: WorldMeshData, vertexIds: ReadonlySet<number>): BufferGeometry | null {
  const authoredIds = mesh.vertexIds;
  if (!authoredIds?.length || vertexIds.size === 0) return null;
  const remaining = new Set(vertexIds);
  remaining.delete(0xffff_ffff);
  const positions: number[] = [];
  const vertices: number[] = [];
  for (let index = 0; index < authoredIds.length && remaining.size > 0; index += 1) {
    if (!remaining.delete(authoredIds[index]!)) continue;
    vertices.push(authoredIds[index]!);
    const offset = index * 3;
    positions.push(mesh.positions[offset]!, mesh.positions[offset + 1]!, mesh.positions[offset + 2]!);
  }
  if (!positions.length) return null;
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(positions), 3));
  bindWorldComponentVertices(geometry, vertices);
  return geometry;
}
//#endregion WorldSceneParsing
//#endregion 🔖️World3dHost
