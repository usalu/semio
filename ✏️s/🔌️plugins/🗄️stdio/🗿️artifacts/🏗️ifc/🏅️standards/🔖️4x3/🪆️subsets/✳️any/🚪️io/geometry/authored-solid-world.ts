/** 🌐 Authorizes an authored cap in its directly represented IFC4.3 world frame. */
import {hasIfcSolidSourceSize,IFC_SOLID_SOURCE_MAX_ENTITIES} from "../solid-source-limits.ts";
import { IfcGeometryGraph, ifcAggregate, ifcMultiply, ifcText, ifcTransform } from "../geometry.ts";
import { ifcCheckpoint, type IfcIoControl } from "../step.ts";
import { IfcExactSolidInput } from "./ifc-exact-solid-input.ts";
import { ifcIsSubtype } from "../../🧬️schema/📚️catalog/🟦️.ts";
import type { IfcSnapshot, IfcValue } from "../../🧬️schema/📸️snapshot/🟦️.ts";
import { equalIfcValueSteps, runIfcEditAsync } from "../../🧬️schema/🔺️diff/🟦️.ts";
import { createIfcPreviewSolidCertifier } from "./closed-solid-preview.ts";
import { certifiedSolidAppearance } from "./certified-solid-appearance.ts";
import { IfcRepresentationCursor } from "./mapping.ts";
import { ifcMatrixOrientation } from "../orientation.ts";
import { IfcStepError, runIfcIoSteps } from "../control.ts";

type Point = readonly [number, number, number];

function capNormal(a: Point, b: Point, c: Point): Point {
  const edges = [b[0] - a[0], b[1] - a[1], b[2] - a[2], c[0] - a[0], c[1] - a[1], c[2] - a[2]];
  const scale = Math.max(...edges.map(Math.abs));
  if (!(scale > 0) || !Number.isFinite(scale)) throw Error("ifc.brep.cap-placement");
  const [ux, uy, uz, vx, vy, vz] = edges.map(value => value / scale) as [number,number,number,number,number,number];
  return [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
}

type Options = { signal: AbortSignal; current: () => void; progress?: IfcIoControl["progress"] };

/** 🧰 Retains one source snapshot and its certificates for the life of this preview. */
export async function prepareIfcAuthoredSolidWorld(source: string, options: Options, limits: IfcIoControl = {}) {
 const { signal, current, progress } = options;
 const guard = () => { signal.throwIfAborted(); current(); };
 guard();
 if (!hasIfcSolidSourceSize(source)) throw Error("ifc.brep.cap-input");
 const control: IfcIoControl = {
  ...limits, signal, batchSize: Math.min(limits.batchSize??128,128),
  progress: update => { guard(); progress?.(update); guard(); },
 };
 const exact=new IfcExactSolidInput(source,control);
 const snapshot=await IfcExactSolidInput.topology(exact,source,control);
 guard();
 let captured: ReturnType<typeof IfcGeometryGraph.capture> | undefined;
 const certify=createIfcPreviewSolidCertifier(source,control,exact);
 const proofs=new Map<bigint,ReturnType<typeof certify>>();
 let ownership:ReturnType<typeof indexBodyOwners>|undefined;
 async function indexBodyOwners(){
  const productShapes=new Map<bigint,number>(),shapeRepresentations=new Map<bigint,number>(),
   mapRepresentations=new Map<bigint,number>(),typeMaps=new Map<bigint,number>(),
   aspectRepresentations=new Map<bigint,number>(),representationItems=new Map<bigint,number>();
  const add=(target:Map<bigint,number>,id:bigint)=>target.set(id,(target.get(id)??0)+1);
  const reference=(target:Map<bigint,number>,value:IfcValue|undefined)=>{
   if(value?.kind==="reference")add(target,value.value);
  };
  const references=(target:Map<bigint,number>,value:IfcValue|undefined)=>{
   if(value?.kind!=="aggregate")return;
   const ids=new Set<bigint>();
   for(const member of value.value)if(member.kind==="reference")ids.add(member.value);
   for(const id of ids)add(target,id);
  };
  if(snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES)throw Error("ifc.brep.cap-owner");
  for(const [index,entry] of snapshot.entities.entries()){
   if(index%128===0){await ifcCheckpoint(control,"certified-body-owners",index,snapshot.entities.length);guard();}
   const {name,args}=entry;
   if(ifcIsSubtype(name,"IFCPRODUCT"))reference(productShapes,args[6]);
   if(ifcIsSubtype(name,"IFCTYPEPRODUCT"))references(typeMaps,args[6]);
   if(name==="IFCPRODUCTDEFINITIONSHAPE")references(shapeRepresentations,args[2]);
   if(name==="IFCREPRESENTATIONMAP")reference(mapRepresentations,args[1]);
   if(name==="IFCSHAPEASPECT")references(aspectRepresentations,args[0]);
   if(name==="IFCSHAPEREPRESENTATION")references(representationItems,args[3]);
  }
  await ifcCheckpoint(control,"certified-body-owners",snapshot.entities.length,snapshot.entities.length);
  guard();
  return {productShapes,shapeRepresentations,mapRepresentations,typeMaps,aspectRepresentations,representationItems};
 }
 const owners=()=>ownership??=indexBodyOwners();
 const matches = (current:IfcSnapshot) => runIfcEditAsync(equalIfcValueSteps(current,snapshot),
  {signal,onProgress:control.progress,yieldEvery:256});
 async function project(productId:bigint,itemId?:bigint){
  guard();
  if(productId<=0n)throw Error("ifc.brep.cap-input");
  captured ??= IfcGeometryGraph.capture(snapshot, control);
  const result=await captured;
  guard();
  const graph=result.artifact;
  if (!graph) throw Error("ifc.brep.cap-source");
  const linked = (value: IfcValue | undefined, type: string, count: number) => {
    const entity = graph.ref(value);
    if (entity.name !== type || entity.args.length !== count || entity.complex?.length) throw Error("ifc.brep.cap-owner");
    return entity;
  };
  const solidItem = (value: IfcValue | undefined) => {
    const entity=graph.ref(value);
    return entity.name==="IFCADVANCEDBREPWITHVOIDS"
     ?linked(value,"IFCADVANCEDBREPWITHVOIDS",2):linked(value,"IFCADVANCEDBREP",1);
  };
  const product = graph.lookup(productId);
  if (!product || !ifcIsSubtype(product.name, "IFCPRODUCT") || product.complex?.length || graph.hasOpening(productId)) {
    throw Error("ifc.brep.cap-owner");
  }
  const local = linked(product.args[5], "IFCLOCALPLACEMENT", 2);
  linked(local.args[1], "IFCAXIS2PLACEMENT3D", 3);
  const shape = linked(product.args[6], "IFCPRODUCTDEFINITIONSHAPE", 3);
  const representations = ifcAggregate(shape.args[2]);
  if (representations.length !== 1) throw Error("ifc.brep.cap-owner");
  const representation = linked(representations[0], "IFCSHAPEREPRESENTATION", 4);
  const items = ifcAggregate(representation.args[3]);
  if (ifcText(representation.args[1]) !== "Body" || !items.length || items.length>8) throw Error("ifc.brep.cap-owner");
  let item,roots=items;
  if(ifcText(representation.args[2])==="AdvancedBrep"){
    const index=await owners();
    if(index.productShapes.get(shape.id)!==1||index.shapeRepresentations.get(representation.id)!==1||
       index.mapRepresentations.has(representation.id)||index.aspectRepresentations.has(representation.id))throw Error("ifc.brep.cap-owner");
    const direct=items.map(solidItem);
    if(new Set(direct.map(entity=>entity.id)).size!==direct.length)throw Error("ifc.brep.cap-owner");
    const slot=itemId===undefined?(direct.length===1?0:-1):direct.findIndex(entity=>entity.id===itemId);
    if(slot<0)throw Error("ifc.brep.cap-owner");
    item=direct[slot]!;
    roots=[items[slot]!];
  }
  else if(ifcText(representation.args[2])==="MappedRepresentation"&&items.length===1){
    const mapped=linked(items[0],"IFCMAPPEDITEM",2);
    const map=linked(mapped.args[0],"IFCREPRESENTATIONMAP",2);
    const sourceRep=linked(map.args[1],"IFCSHAPEREPRESENTATION",4);
    if(ifcText(sourceRep.args[1])!=="Body"||ifcText(sourceRep.args[2])!=="AdvancedBrep"||
      sourceRep.args[0]?.kind!=="reference"||representation.args[0]?.kind!=="reference"||
      sourceRep.args[0].value!==representation.args[0].value||ifcAggregate(sourceRep.args[3]).length!==1||
      graph.directStyle(sourceRep.id).kind!=="none"||!graph.indexedColoursFor(sourceRep.id).next().done)throw Error("ifc.brep.cap-mapping");
    const index=await owners();
    if(index.typeMaps.get(map.id)!==1||index.mapRepresentations.get(sourceRep.id)!==1||
       index.representationItems.get(mapped.id)!==1||index.productShapes.get(shape.id)!==1||
       index.shapeRepresentations.get(representation.id)!==1||index.shapeRepresentations.has(sourceRep.id)||
       index.mapRepresentations.has(representation.id)||index.aspectRepresentations.has(representation.id)||
       index.aspectRepresentations.has(sourceRep.id)||graph.directStyle(mapped.id).kind!=="none"||
       !graph.indexedColoursFor(mapped.id).next().done)throw Error("ifc.brep.cap-mapping");
    item=solidItem(ifcAggregate(sourceRep.args[3])[0]);
  }else throw Error("ifc.brep.cap-owner");
  if(itemId!==undefined&&item.id!==itemId)throw Error("ifc.brep.cap-owner");
  const shell = linked(item.args[0], "IFCCLOSEDSHELL", 1);
  const voidShells=item.name==="IFCADVANCEDBREPWITHVOIDS"
   ?ifcAggregate(item.args[1]).map(value=>linked(value,"IFCCLOSEDSHELL",1)):[];
  if(voidShells.length>7)throw Error("ifc.brep.cap-owner");
  const faces=[shell,...voidShells].flatMap(owner=>ifcAggregate(owner.args[0]));
  if (faces.length < 4 || faces.length > 128) throw Error("ifc.brep.cap-owner");
  const identity = faces.map(value => linked(value, "IFCADVANCEDFACE", 3).id);
  if (new Set(identity).size !== identity.length) throw Error("ifc.brep.cap-owner");
  const context = linked(representation.args[0], "IFCGEOMETRICREPRESENTATIONCONTEXT", 6);
  if (context.args[2]?.kind !== "integer" || context.args[2].value !== 3n) throw Error("ifc.brep.cap-context");
  const placementMatrix = await graph.placementAsync(product.args[5], control);
  guard();
  linked(context.args[4], "IFCAXIS2PLACEMENT3D", 3);
  const direct = ifcMultiply(graph.axis(context.args[4]), placementMatrix);
  const cursor = new IfcRepresentationCursor(graph, roots, direct, Math.min(control.maxDepth ?? 32, 32), Math.min(control.maxValues ?? 65536, 65536));
  const nextLeaf = async () => {
    try { return await runIfcIoSteps(cursor.nextSteps(), control, "certified-solid-map"); }
    catch (error) {
      guard();
      if (error instanceof IfcStepError && error.code !== "io.cancelled") throw new Error("ifc.brep.cap-mapping", {cause:error});
      throw error;
    }
  };
  const leaf = await nextLeaf();
  guard();
  if (leaf?.item.id !== item.id || await nextLeaf()) throw Error("ifc.brep.cap-mapping");
  guard();
  const transform = leaf.world, orientation = ifcMatrixOrientation(transform);
  if (!orientation) throw Error("ifc.brep.cap-placement");
  const [a, b, c, , d, e, f, , g, h, i] = transform;
  const scale = await graph.lengthScaleAsync(control);
  guard();
  if (!(scale > 0) || !Number.isFinite(scale)) throw Error("ifc.brep.cap-units");
  let proof=proofs.get(item.id);
  if(!proof){proof=certify(item.id);proofs.set(item.id,proof);}
  const localMesh=await proof;guard();
  if(localMesh.shell!==shell.id||localMesh.faces.length!==identity.length||localMesh.faces.some((face,index)=>face!==identity[index]))throw Error("ifc.brep.solid-owner");
  const appearance=certifiedSolidAppearance(graph,item.id,localMesh,[productId,representation.id],true);
  if(!appearance)throw Error("ifc.brep.cap-style");
  const cap={positions:localMesh.vertices,triangles:localMesh.triangles};
  const positions = cap.positions.map(point => {
    const moved = ifcTransform(transform, point);
    const world: [number, number, number] = [moved[0] * scale, moved[1] * scale, moved[2] * scale];
    if (!world.every(Number.isFinite)) throw Error("ifc.brep.cap-placement");
    return Object.freeze(world);
  });
  for (const [first, second, third] of cap.triangles) {
    const [nx, ny, nz] = capNormal(cap.positions[first]!, cap.positions[second]!, cap.positions[third]!);
    const [wx, wy, wz] = capNormal(positions[first]!, positions[second]!, positions[third]!);
    const agreement = wx * (a * nx + d * ny + g * nz) +
      wy * (b * nx + e * ny + h * nz) + wz * (c * nx + f * ny + i * nz);
    if (!(agreement * orientation > 0) || !Number.isFinite(agreement)) throw Error("ifc.brep.cap-placement");
  }
  guard();
  return Object.freeze({
    product: productId, item: item.id, shell: shell.id, faceCount: faces.length,
    scale, transform: Object.freeze(transform), style: appearance.faceRgba ? "declared-face-colors" as const : appearance.rgba ? "declared-shell-color" as const : "declared-shell-neutral" as const,
    representationItem: graph.ref(roots[0]).id, bodyItems:items.length,
    ...appearance,
    positions: Object.freeze(positions), triangles: Object.freeze(cap.triangles.map(([a,b,c]) => Object.freeze(orientation < 0 ? [a,c,b] : [a,b,c]))),
  });
 }
 return {matches,project};
}

/** 🧭 Projects one complete certified native solid into its authored world coordinates. */
export async function readIfcAuthoredSolidWorld(source:string,productId:bigint,options:Options){
 options.signal.throwIfAborted();
 if(productId<=0n){options.current();throw Error("ifc.brep.cap-input");}
 return (await prepareIfcAuthoredSolidWorld(source,options)).project(productId);
}
