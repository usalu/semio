import type {IfcSnapshot, IfcEntity, IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcStepError, ifcNumber, ifcCheckpoint, parseIfc4x3Step, parseOwnedGeometrySource, type IfcIoControl} from "./step.ts";
import {IfcEditError,runIfcEditAsync,validateIfcNativeShapeSteps,type IfcApplyOptions} from "../🧬️schema/🔺️diff/🟦️.ts";
import {captureIfcIoControl,captureIfcIoControlScope,drainIfcIoSteps,runIfcIoSteps,type IfcIoSteps,type IfcIoControlScope} from "./control.ts";
import {ifcIsSubtype,ifc4x3Catalog} from "../🧬️schema/📚️catalog/🟦️.ts";
import {captureIfcExchangeGraph} from "./exchange-source.ts";
import {IfcDirectStyleIndex,type IfcRgba} from "./geometry/style.ts";
import {ifcIndexedFaceColoursSteps} from "./geometry/indexed-colour.ts";
import {ifcRectangleExtrusionSteps} from "./geometry/rectangle.ts";
import {ifcPolylineExtrusionSteps} from "./geometry/polyline.ts";
import {ifcIProfileExtrusionSteps} from "./geometry/i-profile.ts";
import {ifcRevolvedAreaSteps} from "./geometry/revolve.ts";
import {ifcGridPlacementSteps} from "./geometry/grid-placement.ts";
import {ifcFixedReferenceSteps,ifcHorizontalSectionedSolidSteps} from "./geometry/sectioned-solid.ts";
import {ifcCircleExtrusionSteps} from "./geometry/circle.ts";
import {ifcRoundedRectangleExtrusionSteps} from "./geometry/rounded.ts";
import {ifcBooleanItem,IfcBooleanWork} from "./geometry/boolean.ts";
import {ifcFacetedBrepSteps} from "./geometry/faceted-brep.ts";
import {ifcPolygonalFaceSetSteps} from "./geometry/polygonal.ts";
import {ifcCsgSolidSteps,ifcStraightSweptDiskSteps} from "./geometry/csg.ts";
import {ifcIndexedBentSweepSteps} from "./geometry/swept-indexed.ts";
import {ifcFaceBasedSurfaceSteps,ifcShellBasedSurfaceSteps} from "./geometry/surface.ts";
import {IfcTriangulatedFaceWork} from "./geometry/triangulated.ts";
import {inspectAdvancedBoundarySteps} from "./geometry/advanced-boundary.ts";
import {ifcArrayMeshWriterFactory} from "./geometry/mesh-writer.ts";
import {IfcRepresentationCursor} from "./geometry/mapping.ts";
import {ifcMatrixOrientation} from "./orientation.ts";
import {captureIfcGeometryControl,type IfcCurveSampling,type IfcGeometryControl} from "./geometry/control.ts";
import type {IfcIndexedQueryEntity} from "../../../../../📚️catalog/🔎️query/🟦️.ts";
import {ifcGeometryVectorSteps} from './geometry/vector.ts';
import {ifcGeometryEntity,ifcGeometryFieldSteps} from "./geometry/source.ts";
export type {IfcGeometryControl,IfcCurveSampling} from "./geometry/control.ts";

/** ⚠️ A conversion explicitly identifies omitted semantics and unsupported geometry. */
export interface IfcExchangeDiagnostic {code: string; severity: "warning" | "error"; message: string; entityIds: bigint[]}
/** 📦 Only completed conversions publish an artifact; fidelity never implies semantic equivalence. */
export interface IfcExchangeOutcome<T> {artifact?: T; fidelity: "lossless" | "geometry" | "partial" | "unsupported"; diagnostics: IfcExchangeDiagnostic[]}
/** 🔺 World coordinates in SI metres, IFC Z-up; indices are zero based. */
export interface IfcTriangleMesh {entityId: bigint; productId?: bigint; name: string; positions: [number, number, number][]; indices: number[];rgba?:IfcRgba;faceRgba?:IfcRgba[];normals?:[number,number,number][];normalIndices?:number[]}
export type IfcDimensions = [number,number,number,number,number,number,number];
export interface IfcUnitMeasure {scale:number;dimensions:IfcDimensions}
const dimensions=(length=0,mass=0,time=0):IfcDimensions=>[length,mass,time,0,0,0,0];
const unitDimensions:Record<string,IfcDimensions>={LENGTHUNIT:dimensions(1),AREAUNIT:dimensions(2),VOLUMEUNIT:dimensions(3),MASSUNIT:dimensions(0,1),TIMEUNIT:dimensions(0,0,1),PLANEANGLEUNIT:dimensions(),FORCEUNIT:dimensions(1,1,-2),PRESSUREUNIT:dimensions(-1,1,-2),MASSDENSITYUNIT:dimensions(-3,1),MOMENTOFINERTIAUNIT:dimensions(4),MODULUSOFELASTICITYUNIT:dimensions(-1,1,-2),SHEARMODULUSUNIT:dimensions(-1,1,-2),LINEARFORCEUNIT:dimensions(0,1,-2),TORQUEUNIT:dimensions(2,1,-2)};
const measureDimensions:Record<string,IfcDimensions>={IFCLENGTHMEASURE:dimensions(1),IFCAREAMEASURE:dimensions(2),IFCVOLUMEMEASURE:dimensions(3),IFCMASSMEASURE:dimensions(0,1),IFCTIMEMEASURE:dimensions(0,0,1),IFCPLANEANGLEMEASURE:dimensions(),IFCFORCEMEASURE:dimensions(1,1,-2),IFCPRESSUREMEASURE:dimensions(-1,1,-2),IFCMODULUSOFELASTICITYMEASURE:dimensions(-1,1,-2),IFCMASSDENSITYMEASURE:dimensions(-3,1),IFCMOMENTOFINERTIAMEASURE:dimensions(4),IFCLINEARFORCEMEASURE:dimensions(0,1,-2),IFCTORQUEMEASURE:dimensions(2,1,-2)};
/** 🧰 Evaluate supported swept profiles with the same admission and sampling for placed and type geometry. */
export function ifcExtrudedAreaSteps(graph:IfcGeometryGraph,item:IfcEntity,frame:IfcMatrix,scale:number,policy:IfcCurveSampling,maxValues:number,composite?:{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}}):IfcIoSteps<Pick<IfcTriangleMesh,"positions"|"indices">>{
  switch(graph.ref(item.args[0]).name){
    case "IFCISHAPEPROFILEDEF": return ifcIProfileExtrusionSteps(graph,item,frame,scale,policy,maxValues);
    case "IFCRECTANGLEPROFILEDEF": return ifcRectangleExtrusionSteps(graph,item,frame,scale,maxValues);
    case "IFCCIRCLEPROFILEDEF":
    case "IFCCIRCLEHOLLOWPROFILEDEF":
    case "IFCELLIPSEPROFILEDEF": return ifcCircleExtrusionSteps(graph,item,frame,scale,policy,maxValues);
    case "IFCROUNDEDRECTANGLEPROFILEDEF": return ifcRoundedRectangleExtrusionSteps(graph,item,frame,scale,policy,maxValues);
    default: return ifcPolylineExtrusionSteps(graph,item,frame,scale,policy,maxValues,composite);
  }
}

/** 📐 Resolve the single declared project plane angle unit used by revolved solids. */
export async function ifcPlaneAngleScale(graph:IfcGeometryGraph,control:IfcIoControl):Promise<number>{
  const units=await graph.projectUnitsAsync(control),batch=control.batchSize??1024;
  let angular:IfcEntity|undefined;
  for(const [index,unit] of units.entries()){
    if(index%batch===0)await ifcCheckpoint(control,"revolution-units",index,units.length);
    if(!ifcIsSubtype(unit.name,"IFCNAMEDUNIT")||unit.args[1]?.kind!=="enum"||unit.args[1].value!=="PLANEANGLEUNIT")continue;
    if(angular)throw new IfcStepError("geometry.units","Exactly one declared project plane angle unit is required");
    angular=unit;
  }
  if(!angular)throw new IfcStepError("geometry.units","Exactly one declared project plane angle unit is required");
  return (await graph.unitMeasureAsync(angular,control)).scale;
}

const geometryItemNames=new Set(['IFCTRIANGULATEDFACESET','IFCPOLYGONALFACESET','IFCFACETEDBREP','IFCFACETEDBREPWITHVOIDS','IFCCSGSOLID','IFCBOOLEANRESULT','IFCBOOLEANCLIPPINGRESULT','IFCFACEBASEDSURFACEMODEL','IFCSHELLBASEDSURFACEMODEL','IFCEXTRUDEDAREASOLID','IFCREVOLVEDAREASOLID','IFCSWEPTDISKSOLID','IFCSECTIONEDSOLIDHORIZONTAL','IFCFIXEDREFERENCESWEPTAREASOLID']);
export const ifcEqualDimensions=(a:IfcDimensions,b:IfcDimensions):boolean=>a.every((n,i)=>n===b[i]);
type Vec = [number, number, number];
export type IfcMatrix = [number,number,number,number,number,number,number,number,number,number,number,number,number,number,number,number];
export const ifcIdentity = (): IfcMatrix => [1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1];
export function ifcMultiply(a: IfcMatrix, b: IfcMatrix): IfcMatrix {
  return Array.from({length:16},(_,i)=>[0,1,2,3].reduce((sum,k)=>sum+a[k*4+i%4]!*b[Math.floor(i/4)*4+k]!,0)) as IfcMatrix;
}
export function ifcTransform(m: IfcMatrix, p: Vec): Vec {return [0,1,2].map(i=>m[i]!*p[0]+m[4+i]!*p[1]+m[8+i]!*p[2]+m[12+i]!) as Vec;}
const cross = (a: Vec,b: Vec): Vec => [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
/** 🧭️ Scale before normalizing finite axes so extreme original magnitudes remain usable. */
export const ifcNormalizeDirection = (v: Vec): Vec => {const scale=Math.max(...v.map(Math.abs));if(!scale||!Number.isFinite(scale))throw new IfcStepError("exchange.axis","Non-zero finite axis required");const scaled=v.map(n=>n/scale) as Vec,length=Math.hypot(...scaled);return scaled.map(n=>n/length) as Vec;};
export const ifcAggregate = (v: IfcValue|undefined): IfcValue[] => {if(v?.kind!=="aggregate")throw new IfcStepError("exchange.aggregate","Aggregate argument required");return v.value;};
export const ifcText = (v: IfcValue|undefined): string => v?.kind==="string"?v.value:"";

/** 🗺️ Schema-neutral graph queries provide reusable IFC placements and SI unit inference. */
export class IfcGeometryGraph {
  readonly #index = new Map<bigint,IfcIndexedQueryEntity<IfcValue>&{readonly entity:IfcEntity}>();
  private readonly projects:IfcEntity[]=[];
  #ownedHasCoordinates:((id:bigint)=>boolean)|undefined;
  hasOwnedCoordinates(id:bigint){return this.#ownedHasCoordinates?.(id)===true;}
  #ownedCollinear:((id:bigint,ordinals:readonly number[])=>IfcIoSteps<boolean|undefined>)|undefined;
  *ownedCollinear(id:bigint,ordinals:readonly number[]):IfcIoSteps<boolean|undefined>{if(this.#ownedCollinear)return yield* this.#ownedCollinear(id,ordinals);}
  readonly #textureMaps=new Map<bigint,IfcEntity[]>();
  readonly #gridOwners=new Map<bigint,{grid:IfcEntity;group:number}[]>();
  private readonly styles=new IfcDirectStyleIndex();
  readonly snapshot: IfcSnapshot;
  private constructor(snapshot: IfcSnapshot) {this.snapshot=snapshot;}
  /** 🗺️ Index only a centrally admitted private graph, with original cancellation between bounded row batches. */
  static async capture(source:IfcSnapshot,control:IfcIoControl={}):Promise<IfcExchangeOutcome<IfcGeometryGraph>> {
    control=captureIfcIoControl(control);
    const admitted=await captureIfcExchangeGraph(source,control);if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};
    return {artifact:await IfcGeometryGraph.#indexOwned(admitted.artifact,control),fidelity:"lossless",diagnostics:[]};
  }
  /** 📥 Reads native STEP inside the owning worker, with progress sent across the message boundary. */
  static async readWorkerStep(source:string):Promise<{snapshot:IfcSnapshot;geometry:IfcExchangeOutcome<IfcTriangleMesh[]>}> {
    if(typeof source!=="string")throw new IfcStepError("step.input","Native STEP text is required");
    const worker=globalThis as unknown as {
      WorkerGlobalScope?:new (...args:never[])=>object;
      postMessage?:(message:{kind:"progress";phase:string;completed:number;total:number})=>void;
    };
    if(!worker.WorkerGlobalScope||!(worker instanceof worker.WorkerGlobalScope)||typeof worker.postMessage!=="function"){
      throw new IfcStepError("io.worker","An IFC STEP worker is required");
    }
    const post=worker.postMessage.bind(worker);
    let latest=-Infinity,admitted=false;
    const progress:NonNullable<IfcIoControl["progress"]>=event=>{
      const phase=event.phase,now=performance.now(),entering=!admitted&&phase==="native-shape";
      if(!entering&&now-latest<50)return;
      if(entering)admitted=true;
      latest=now;
      post({kind:"progress",phase,completed:event.completed,total:event.total});
    };
    const captured=captureIfcGeometryControl({progress});
    const scope=captureIfcIoControlScope(captured);
    const control=scope.control;
    return scope.run(async()=>{
      const {snapshot,collinear,hasCoordinates}=await parseOwnedGeometrySource(source,control);
      await ifcCheckpoint(control,"native-shape",0,snapshot.entities.length);
      const options:IfcApplyOptions={signal:control.signal,maxEntities:control.maxEntities,maxValues:control.maxValues,maxDepth:control.maxDepth,yieldEvery:control.batchSize,
        onProgress:progress=>control.progress?.({...progress,phase:"native-shape"})};
      try {
        await runIfcEditAsync(validateIfcNativeShapeSteps(snapshot,"snapshot",options),options);
      } catch(error) {
        scope.rethrowCallerFailure();
        if(!(error instanceof IfcEditError))throw error;
        if(error.code==="cancelled")throw new IfcStepError("io.cancelled",error.message);
        return {snapshot,geometry:{fidelity:"unsupported",diagnostics:[{code:"exchange.graph",severity:"error",message:error.message,entityIds:[]}]}};
      }
      const graph=await IfcGeometryGraph.#indexOwned(snapshot,control);graph.#ownedCollinear=collinear;graph.#ownedHasCoordinates=hasCoordinates;
      return {snapshot,geometry:await extractIfcGraphTriangles(graph,captured,scope)};
    });
  }
  static async #indexOwned(snapshot:IfcSnapshot,control:IfcIoControl):Promise<IfcGeometryGraph> {
    const graph=new IfcGeometryGraph(snapshot),batch=control.batchSize!,total=snapshot.entities.length;
    for(let index=0;index<total;index++){
      if(index%batch===0)await ifcCheckpoint(control,'index-entities',index,total);
      const entity=graph.snapshot.entities[index]!;if(entity.name==="IFCGRID"){for(let group=0;group<3;group++){const roster=entity.args[7+group];if(roster?.kind!=="aggregate")continue;for(let n=0;n<roster.value.length;n++){if(n%batch===0)await ifcCheckpoint(control,"index-grid-axes",n,roster.value.length);const member=roster.value[n];if(member?.kind==="reference"){const rows=graph.#gridOwners.get(member.value),entry={grid:entity,group};if(rows)rows.push(entry);else graph.#gridOwners.set(member.value,[entry]);}}}}graph.styles.observe(entity);if(entity.name==="IFCINDEXEDTRIANGLETEXTUREMAP"&&entity.args[1]?.kind==="reference"){const id=entity.args[1].value,rows=graph.#textureMaps.get(id);if(rows)rows.push(entity);else graph.#textureMaps.set(id,[entity]);}graph.#index.set(entity.id,Object.freeze({entity,ordinal:index}));if(entity.name==="IFCPROJECT"&&graph.projects.length<2)graph.projects.push(entity);
    }
    await ifcCheckpoint(control,'index-entities',total,total);
    return graph;
  }
  /** 🗺️ Matches a representation context against the single captured project's declared context roster. */
  async hasProjectContext(id:bigint,control:IfcIoControl):Promise<boolean>{
    const contexts=this.projects.length===1?this.projects[0]!.args[7]:undefined;
    if(contexts?.kind!=="aggregate")return false;
    for(const [index,context] of contexts.value.entries()){
      if(index% (control.batchSize!) ===0)await ifcCheckpoint(control,"project-contexts",index,contexts.value.length);
      if(context.kind==="reference"&&context.value===id)return true;
    }
    return false;
  }
  /** 🗺️ Borrow source-indexed grid owners for one axis. */
  *gridOwnersFor(id:bigint):IterableIterator<{grid:IfcEntity;group:number}>{yield* this.#gridOwners.get(id)??[];}
  /** 🗺️ Borrow indexed direct texture-map candidates in source order. */
  *textureMapsFor(id:bigint):IterableIterator<IfcEntity>{yield* this.#textureMaps.get(id)??[];}
  /** 🎨 Borrow indexed face-color candidates from the captured graph. */
  *indexedColoursFor(id:bigint):IterableIterator<IfcEntity>{yield* this.styles.indexedColoursFor(id);}
  /** 🎨 Borrow indexed styled-item candidates in source order. */
  *styledItemsFor(id:bigint):IterableIterator<IfcEntity>{yield* this.styles.styledItemsFor(id);}
  /** 🎨 Resolve a direct style only through this captured graph. */
  directStyle(id:bigint){return this.styles.style(id,key=>this.lookup(key));}
  /** 🕳️ Detect a host whose relational opening requires neutral style. */
  hasOpening(id:bigint){return this.styles.openingHost(id);}
  /** 📍️ Borrow the actual admitted row and immutable source ordinal for catalog-owned queries. */
  indexed(id:bigint){return this.#index.get(id);}
  /** 🔗️ Resolve only an actual captured entity identity through the canonical source index. */
  lookup(id:bigint):IfcEntity|undefined{return this.#index.get(id)?.entity;}
  ref(value: IfcValue|undefined): IfcEntity {
    const entity=value?.kind==="reference"?this.lookup(value.value):undefined;
    if(!entity)throw new IfcStepError("exchange.reference","Existing entity reference required");
    return entity;
  }
  vector(value: IfcValue|undefined): Vec {
    return drainIfcIoSteps(ifcGeometryVectorSteps(this,value));
  }
  axis(value: IfcValue|undefined): IfcMatrix {
    const axis=this.ref(value),dimension=axis.name==="IFCAXIS2PLACEMENT3D"?3:axis.name==="IFCAXIS2PLACEMENT2D"?2:0;
    if(!dimension||axis.args.length!==dimension||axis.complex?.length)throw new IfcStepError("exchange.placement","A simple Cartesian placement with its declared arguments is required");
    const coordinate=(value:IfcValue|undefined,kind:string):Vec=>{
      if(kind!=='IFCCARTESIANPOINT'&&kind!=='IFCDIRECTION')throw new IfcStepError('exchange.placement','A declared placement coordinate role is required');try{return drainIfcIoSteps(ifcGeometryVectorSteps(this,value,kind,dimension));}catch(error){if(error instanceof IfcStepError&&(error.code==="geometry.declaration"||error.code==="exchange.vector"||error.code==="geometry.domain"))throw new IfcStepError("exchange.placement",error.message);throw error;}
    };
    const origin=coordinate(axis.args[0],"IFCCARTESIANPOINT");
    let x:Vec,z:Vec;
    const direction=(value:IfcValue|undefined,fallback:Vec):Vec=>{
      if(value?.kind==="unset")return fallback;
      if(value?.kind!=="reference")throw new IfcStepError("exchange.placement","Optional placement directions must be explicit references or unset");
      return ifcNormalizeDirection(coordinate(value,"IFCDIRECTION"));
    };
    if(dimension===3) {
      if((axis.args[1]?.kind==="unset")!==(axis.args[2]?.kind==="unset"))throw new IfcStepError("exchange.placement","Axis and RefDirection must both be supplied or both be unset");
      z=direction(axis.args[1],[0,0,1]);x=direction(axis.args[2],[1,0,0]);
    } else {z=[0,0,1];x=direction(axis.args[1],[1,0,0]);}
    const y=ifcNormalizeDirection(cross(z,x));x=ifcNormalizeDirection(cross(y,z));
    return [...x,0,...y,0,...z,0,...origin,1] as IfcMatrix;
  }
  /** 🧭️ Validate placement chains against one immutable original source in bounded steps. */
  static *placementValiditySteps(snapshot:IfcSnapshot,values:readonly (IfcValue|undefined)[]):IfcIoSteps<boolean[]>{
    const graph=new IfcGeometryGraph(snapshot);
    for(let ordinal=0;ordinal<snapshot.entities.length;ordinal++){
      yield;const entity=snapshot.entities[ordinal]!;
      if(graph.#index.has(entity.id))return values.map(()=>false);
      graph.#index.set(entity.id,Object.freeze({entity,ordinal}));
      if(entity.name==="IFCGRID")for(let group=0;group<3;group++){
        const roster=entity.args[7+group];if(roster?.kind!=="aggregate")continue;
        for(const member of roster.value){yield;if(member.kind==="reference"){const rows=graph.#gridOwners.get(member.value),entry={grid:entity,group};if(rows)rows.push(entry);else graph.#gridOwners.set(member.value,[entry]);}}
      }
    }
    const result:boolean[]=[];
    for(const value of values){
      yield;
      try{const matrix=yield* graph.placementSteps(value);result.push(matrix.every(Number.isFinite)&&!!ifcMatrixOrientation(matrix));}
      catch(error){if(!(error instanceof IfcStepError))throw error;result.push(false);}
    }
    return result;
  }
  placement(value:IfcValue|undefined):IfcMatrix{return drainIfcIoSteps(this.placementSteps(value));}
  placementAsync(value:IfcValue|undefined,control:IfcIoControl={}):Promise<IfcMatrix>{return runIfcIoSteps(this.placementSteps(value),control,"placements");}
  private *placementSteps(value:IfcValue|undefined,active=new Set<bigint>()):IfcIoSteps<IfcMatrix>{
    yield;
    if(!value||value.kind==="unset")return ifcIdentity();
    const entity=this.ref(value);
    if(active.has(entity.id)||active.size>=256)throw new IfcStepError("exchange.placement-cycle","Cyclic or too deep object placement");
    active.add(entity.id);try{if(entity.name==="IFCGRIDPLACEMENT"){const grid=yield* ifcGridPlacementSteps(this,entity),parent=yield* this.placementSteps(grid.parent,active);yield;return ifcMultiply(parent,grid.local);}if(entity.name!=="IFCLOCALPLACEMENT"||entity.args.length!==2)throw new IfcStepError("exchange.placement","An admitted local or grid placement is required");const parent=yield* this.placementSteps(entity.args[0],active);yield;return ifcMultiply(parent,this.axis(entity.args[1]));}finally{active.delete(entity.id);}
  }
  lengthScale():number{return drainIfcIoSteps(this.lengthScaleSteps());}
  lengthScaleAsync(control:IfcIoControl={}):Promise<number>{return runIfcIoSteps(this.lengthScaleSteps(),control,"units");}
  projectUnitsAsync(control:IfcIoControl={}):Promise<IfcEntity[]>{return runIfcIoSteps(this.projectUnitsSteps(),control,"units");}
  private *projectUnitsSteps():IfcIoSteps<IfcEntity[]>{
    yield;if(this.projects.length!==1)throw new IfcStepError("exchange.units","Exactly one project is required to resolve geometry units");
    const units=this.ref(this.projects[0]!.args[8]);
    if(units.name!=="IFCUNITASSIGNMENT"||units.args.length!==1)throw new IfcStepError("exchange.units","Declared project unit assignment required");
    const result:IfcEntity[]=[];
    for(const value of ifcAggregate(units.args[0])){
      yield;const unit=this.ref(value),named=ifcIsSubtype(unit.name,"IFCNAMEDUNIT");
      if(!named&&unit.name!=="IFCDERIVEDUNIT"&&unit.name!=="IFCMONETARYUNIT")throw new IfcStepError("exchange.units","Assignment members must be declared units");
      result.push(unit);
    }
    return result;
  }
  private *lengthScaleSteps():IfcIoSteps<number>{
    const units=yield* this.projectUnitsSteps();let selected:IfcEntity|undefined;
    for(const unit of units){yield;if(ifcIsSubtype(unit.name,"IFCNAMEDUNIT")&&unit.args[1]?.kind==="enum"&&unit.args[1].value==="LENGTHUNIT"){if(selected)throw new IfcStepError("exchange.units","One project length unit is required");selected=unit;}}
    if(!selected)throw new IfcStepError("exchange.units","One project length unit is required");
    return (yield* this.unitMeasureSteps(selected)).scale;
  }
  unitScale(unit:IfcEntity):number {return this.unitMeasure(unit).scale;}
  unitMeasure(unit:IfcEntity):IfcUnitMeasure{return drainIfcIoSteps(this.unitMeasureSteps(unit));}
  unitMeasureAsync(unit:IfcEntity,control:IfcIoControl={}):Promise<IfcUnitMeasure>{return runIfcIoSteps(this.unitMeasureSteps(unit),control,"units");}
  private *unitMeasureSteps(unit:IfcEntity,active=new Set<bigint>()):IfcIoSteps<IfcUnitMeasure>{
    yield;if(active.has(unit.id)||active.size>=64)throw new IfcStepError("exchange.units","Cyclic or too deep unit definition");
    active.add(unit.id);try{const type=unit.args[1];
    if(type?.kind!=="enum"||!unitDimensions[type.value])throw new IfcStepError("exchange.units","Unsupported physical unit type");
    const expected=unitDimensions[type.value]!,declaration=ifc4x3Catalog.types[unit.name==="IFCDERIVEDUNIT"?"IFCDERIVEDUNITENUM":"IFCUNITENUM"];let result:IfcUnitMeasure;
    if(!declaration?.members.includes(type.value)||unit.args.length!==4)throw new IfcStepError("exchange.units","Declared physical unit arguments required");
    if(unit.name==="IFCSIUNIT"&&unit.args[3]?.kind==="enum") {
      const names:Record<string,{type:string;base:number;power:number}>={METRE:{type:"LENGTHUNIT",base:1,power:1},SQUARE_METRE:{type:"AREAUNIT",base:1,power:2},CUBIC_METRE:{type:"VOLUMEUNIT",base:1,power:3},GRAM:{type:"MASSUNIT",base:.001,power:1},SECOND:{type:"TIMEUNIT",base:1,power:1},NEWTON:{type:"FORCEUNIT",base:1,power:1},PASCAL:{type:"PRESSUREUNIT",base:1,power:1},RADIAN:{type:"PLANEANGLEUNIT",base:1,power:1}};
      const named=names[unit.args[3].value],prefix=unit.args[2],prefixes:Record<string,number>={EXA:1e18,PETA:1e15,TERA:1e12,GIGA:1e9,MEGA:1e6,KILO:1e3,HECTO:1e2,DECA:10,DECI:.1,CENTI:.01,MILLI:.001,MICRO:1e-6,NANO:1e-9,PICO:1e-12,FEMTO:1e-15,ATTO:1e-18};
      if(!named||named.type!==type.value||(prefix?.kind!=="unset"&&(prefix?.kind!=="enum"||!(prefix.value in prefixes))))throw new IfcStepError("exchange.unit-dimensions","SI unit name, prefix and physical type disagree");
      result={scale:named.base*(prefix.kind==="enum"?prefixes[prefix.value]!:1)**named.power,dimensions:[...unitDimensions[named.type]!]};
    } else if(unit.name==="IFCDERIVEDUNIT") {
      result={scale:1,dimensions:dimensions()};const elements=ifcAggregate(unit.args[0]);if(!elements.length)throw new IfcStepError("exchange.units","Derived unit requires elements");
      for(const value of elements) {
        yield;const element=this.ref(value);if(element.name!=="IFCDERIVEDUNITELEMENT"||element.args.length!==2||element.args[1]?.kind!=="integer")throw new IfcStepError("exchange.units","Derived unit element and integral exponent required");
        const child=this.ref(element.args[0]);if(!ifcIsSubtype(child.name,"IFCNAMEDUNIT"))throw new IfcStepError("exchange.units","Derived elements require named units");
        const exponent=ifcNumber(element.args[1]);if(elements.length===1&&exponent===1)throw new IfcStepError("exchange.units","A sole exponent-one element must use its named unit");
        if(!Number.isSafeInteger(exponent)||Math.abs(exponent)>64)throw new IfcStepError("exchange.units","Unsupported derived unit exponent");
        const measure=yield* this.unitMeasureSteps(child,active);yield;
        result.scale*=measure.scale**exponent;result.dimensions=result.dimensions.map((n,i)=>n+measure.dimensions[i]!*exponent) as IfcDimensions;
      }
    } else if(unit.name==="IFCCONVERSIONBASEDUNIT") {
      const declaration=this.ref(unit.args[0]);if(declaration.name!=="IFCDIMENSIONALEXPONENTS"||declaration.args.length!==7||declaration.args.some(v=>v.kind!=="integer"))throw new IfcStepError("exchange.unit-dimensions","Seven declared dimension exponents required");
      const declared=declaration.args.map(ifcNumber) as IfcDimensions,factor=this.ref(unit.args[3]);if(factor.name!=="IFCMEASUREWITHUNIT"||factor.args.length!==2)throw new IfcStepError("exchange.units","Conversion factor requires measure with unit");
      yield;const nominal=factor.args[0],scalar=nominal?.kind==="typedValue"&&nominal.value.items.length===1?nominal.value.items[0]:nominal,measure=yield* this.unitMeasureSteps(this.ref(factor.args[1]),active);
      if(nominal?.kind!=="typedValue"||nominal.value.items.length!==1||!measureDimensions[nominal.value.name]||!ifcEqualDimensions(measureDimensions[nominal.value.name]!,declared))throw new IfcStepError("exchange.unit-dimensions","Conversion nominal measure must agree with declared physical dimensions");
      if(!ifcEqualDimensions(declared,measure.dimensions))throw new IfcStepError("exchange.unit-dimensions","Conversion dimensions disagree with factor unit");
      result={scale:ifcNumber(scalar)*measure.scale,dimensions:declared};
    } else throw new IfcStepError("exchange.units","Unsupported physical unit definition");
    if(!ifcEqualDimensions(result.dimensions,expected))throw new IfcStepError("exchange.unit-dimensions",`Physical dimensions disagree with ${type.value}`);
    if(!Number.isFinite(result.scale)||result.scale<=0)throw new IfcStepError("exchange.units","Positive finite unit scale required");
    yield;return result;}finally{active.delete(unit.id);}
  }
}

/** 🔍 Extract represented triangulations; unsupported representation items are never hidden. */
export async function extractIfc4x3Triangles(snapshot: IfcSnapshot,control: IfcGeometryControl={}): Promise<IfcExchangeOutcome<IfcTriangleMesh[]>> {
  const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;
  const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));
  if(!admitted.artifact)return {fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};
  return scope.run(()=>extractIfcGraphTriangles(admitted.artifact!,captured,scope));
}

/** 📐 Projects privately parsed STEP and retains the native snapshot with exactly one graph admission. */
export const readIfc4x3StepWorkerPreview=IfcGeometryGraph.readWorkerStep;

async function extractIfcGraphTriangles(graph:IfcGeometryGraph,captured:ReturnType<typeof captureIfcGeometryControl>,scope:IfcIoControlScope):Promise<IfcExchangeOutcome<IfcTriangleMesh[]>> {
  const control=scope.control,snapshot=graph.snapshot;
  await ifcCheckpoint(control,"geometry",0,snapshot.entities.length);
  const diagnostics:IfcExchangeDiagnostic[]=[],meshes:IfcTriangleMesh[]=[];
  let remainingValues=control.maxValues!;
  let remainingAdvancedNodes=Math.min(4096,control.maxValues!);
  let currentStyle:IfcRgba|undefined;
  const publish=async(mesh:IfcTriangleMesh,frame:IfcMatrix,winding:'represented'|'outward')=>{const values=mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0)+(mesh.faceRgba?.length??0)*4;if(!Number.isSafeInteger(values)||values>remainingValues)throw new IfcStepError('geometry.limit','Geometry coordinates and indices exceed the original value grant');const sign=ifcMatrixOrientation(frame);if(!sign)throw new IfcStepError('geometry.placement','Finite nonsingular geometry frame required');if(sign<0&&winding==='represented'){function* reverse():IfcIoSteps<void>{for(let at=0;at<mesh.indices.length;at+=3){yield;[mesh.indices[at+1],mesh.indices[at+2]]=[mesh.indices[at+2]!,mesh.indices[at+1]!];if(mesh.normalIndices)[mesh.normalIndices[at+1],mesh.normalIndices[at+2]]=[mesh.normalIndices[at+2]!,mesh.normalIndices[at+1]!];}}await runIfcIoSteps(reverse(),control,'mesh-orientation');}remainingValues-=values;meshes.push(currentStyle?{...mesh,rgba:currentStyle}:mesh);};
  let scale:number,angleScale:number|undefined;
  try {scale=await graph.lengthScaleAsync(control);} catch(error) {scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;return {fidelity:"unsupported",diagnostics:[{code:"exchange.units",severity:"error",message:String(error),entityIds:[]}]};}
  const visitedItems=new Set<bigint>(),validatedTriangulatedSources=new Set<bigint>();
  const relations=new Map<bigint,IfcEntity[]>(),openingRelations=new Map<bigint,IfcEntity[]>(),successfulRelations=new Set<bigint>(),cutHosts=new Set<bigint>(),openingFailures=new Map<bigint,string>();
  for(let i=0;i<snapshot.entities.length;i++){
    if(i%(control.batchSize!)===0)await ifcCheckpoint(control,"opening-index",i,snapshot.entities.length);
    const relation=snapshot.entities[i]!;if(relation.name!=="IFCRELVOIDSELEMENT")continue;
    const host=relation.args[4],opening=relation.args[5];
    if(host?.kind!=="reference"||opening?.kind!=="reference")continue;
    const hostRows=relations.get(host.value)??[];hostRows.push(relation);relations.set(host.value,hostRows);
    const openingRows=openingRelations.get(opening.value)??[];openingRows.push(relation);openingRelations.set(opening.value,openingRows);
  }
  let remainingBooleanWork=captured.booleanEvaluation.maxWork;
  const operand=async(product:IfcEntity)=>{
    if(!ifcIsSubtype(product.name,"IFCPRODUCT"))throw new IfcStepError("geometry.opening-operand","An IFC product is required");
    const shape=graph.ref(product.args[6]);if(shape.name!=="IFCPRODUCTDEFINITIONSHAPE"||shape.args.length!==3||shape.complex?.length)throw new IfcStepError("geometry.opening-operand","One product definition shape is required");
    const representations=ifcAggregate(shape.args[2]);if(representations.length!==1)throw new IfcStepError("geometry.opening-operand","One exact body representation is required");
    const representation=graph.ref(representations[0]),context=graph.ref(representation.args[0]);
    if(representation.name!=="IFCSHAPEREPRESENTATION"||representation.args.length!==4||representation.complex?.length||ifcText(representation.args[1]).toUpperCase()!=="BODY"||ifcText(representation.args[2]).toUpperCase()!=="SWEPTSOLID")throw new IfcStepError("geometry.opening-operand","A declared Body SweptSolid shape representation is required");
    const items=ifcAggregate(representation.args[3]);if(items.length!==1)throw new IfcStepError("geometry.opening-operand","One exact represented solid is required");
    const item=graph.ref(items[0]);if(item.name!=="IFCEXTRUDEDAREASOLID")throw new IfcStepError("geometry.opening-operand","An extruded area solid is required");let parent=context;
    if(context.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT")parent=graph.ref(context.args[6]);
    if(parent.name!=="IFCGEOMETRICREPRESENTATIONCONTEXT")throw new IfcStepError("geometry.opening-operand","A geometric representation context is required");
    return{item,world:ifcMultiply(graph.axis(parent.args[4]),await graph.placementAsync(product.args[5],control))};
  };
  for(const [hostId,rows] of relations){
    if(remainingBooleanWork<1){openingFailures.set(hostId,"The shared Boolean work grant is exhausted");continue;}
    const host=graph.lookup(hostId);if(!host||rows.length>255){openingFailures.set(hostId,"A bounded existing host and at most 255 openings are required");continue;}
    let work:IfcBooleanWork|undefined;
    try{
      if(!ifcIsSubtype(host.name,"IFCELEMENT"))throw new IfcStepError("geometry.opening-operand","The relating object must be an IfcElement");
      const operands=[await operand(host)],openingIds=new Set<bigint>();
      for(const row of rows){
        await ifcCheckpoint(control,"opening-operands",operands.length,rows.length+1);
        if(row.args.length!==6||row.complex?.length)throw new IfcStepError("geometry.opening-operand","A simple declared IfcRelVoidsElement is required");
        const opening=graph.ref(row.args[5]);if(!ifcIsSubtype(opening.name,"IFCOPENINGELEMENT")||openingIds.has(opening.id))throw new IfcStepError("geometry.opening-operand","Distinct declared opening elements are required");
        openingIds.add(opening.id);operands.push(await operand(opening));
      }
      const sourceStyle=graph.directStyle(operands[0]!.item.id);
      work=new IfcBooleanWork(control,{...captured.booleanEvaluation,maxWork:remainingBooleanWork},captured.curveSampling);
      const result=await work.subtractPlaced(graph,operands,scale,remainingValues,visitedItems);
      if(result.kind==="mesh")await publish({...result.mesh,entityId:operands[0]!.item.id,productId:host.id,name:ifcText(host.args[2])},ifcIdentity(),"outward");
      else diagnostics.push({code:"geometry.empty-boolean",severity:"warning",message:"Opening subtraction leaves an empty host",entityIds:[host.id]});
      if(sourceStyle.kind!=="none")diagnostics.push({code:"geometry.style-unsupported",severity:"warning",message:"Relational opening results do not preserve directly styled source items",entityIds:[host.id,operands[0]!.item.id]});
      cutHosts.add(hostId);for(const row of rows)successfulRelations.add(row.id);
    }catch(error){scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;openingFailures.set(hostId,String(error));}
    finally{if(work){remainingBooleanWork-=work.work;work.close();}}
  }
  const booleanWork=remainingBooleanWork>0?new IfcBooleanWork(control,{...captured.booleanEvaluation,maxWork:remainingBooleanWork},captured.curveSampling):undefined;
  try{
  for(let i=0;i<snapshot.entities.length;i++) {
    if(i>0&&i%(control.batchSize!)===0)await ifcCheckpoint(control,"geometry",i,snapshot.entities.length);
    const product=snapshot.entities[i]!,definition=product.args[6];
    if(product.name==="IFCRELVOIDSELEMENT"){if(successfulRelations.has(product.id))continue;const ids=[product.id];let resolved=true;for(const ordinal of [4,5]){const value=product.args[ordinal];if(value?.kind==="reference"&&graph.lookup(value.value))ids.push(value.value);else resolved=false;}diagnostics.push({code:resolved?"geometry.opening-subtraction":"geometry.opening-reference",severity:resolved?"warning":"error",message:resolved?(openingFailures.get(ids[1]!)??"Relational opening subtraction could not complete"):"Opening relation requires existing host and opening references",entityIds:ids});continue;}
    if(!ifcIsSubtype(product.name,"IFCPRODUCT"))continue;
    if(cutHosts.has(product.id))continue;
    const uses=openingRelations.get(product.id);if(uses?.length&&uses.every(row=>successfulRelations.has(row.id)))continue;
    if(definition?.kind!=="reference"||graph.lookup(definition.value)?.name!=="IFCPRODUCTDEFINITIONSHAPE")continue;
    try {
      let world:IfcMatrix;
      const placement=product.args[5]?.kind==="reference"?graph.ref(product.args[5]):undefined;
      if(placement?.name==="IFCLINEARPLACEMENT"){
        if(placement.args.length!==3||placement.complex?.length||placement.args[0]?.kind!=="reference")throw new IfcStepError("exchange.placement","An explicit parent and simple linear placement are required");
        const relative=graph.ref(placement.args[1]),fallback=graph.ref(placement.args[2]);
        if(relative.name!=="IFCAXIS2PLACEMENTLINEAR"||relative.args.length!==3||relative.complex?.length||fallback.name!=="IFCAXIS2PLACEMENT3D")throw new IfcStepError("exchange.placement","Declared linear and Cartesian placement axes are required");
        const location=graph.ref(relative.args[0]);
        if(location.name!=="IFCPOINTBYDISTANCEEXPRESSION"||location.args.length!==5||location.complex?.length)throw new IfcStepError("exchange.placement","A declared point by distance is required");
        if(fallback.args[1]?.kind==="reference"&&fallback.args[2]?.kind==="reference"){
          const z=ifcNormalizeDirection(graph.vector(fallback.args[1])),x=ifcNormalizeDirection(graph.vector(fallback.args[2]));
          if(Math.hypot(...cross(z,x))<=1e-12)throw new IfcStepError("exchange.placement","Stable nonparallel Cartesian fallback axes are required");
        }
        const parent=await graph.placementAsync(placement.args[0],control);
        await ifcCheckpoint(control,"placements",0,1);
        world=ifcMultiply(parent,graph.axis(placement.args[2]));
        if(!world.every(Number.isFinite)||!ifcMatrixOrientation(world))throw new IfcStepError("exchange.placement","A finite nonsingular authored Cartesian fallback is required");
        diagnostics.push({code:"geometry.linear-placement-fallback",severity:"warning",message:"Preview uses the authored Cartesian fallback for linear placement; it is not independently verified.",entityIds:[product.id,placement.id,fallback.id]});
      }else world=await graph.placementAsync(product.args[5],control);
      const shape=graph.ref(definition);
      const representations=ifcAggregate(shape.args[2]);
      for(let ri=0;ri<representations.length;ri++) {
        if(ri%(control.batchSize!)===0)await ifcCheckpoint(control,"representations",ri,representations.length);
        const representation=graph.ref(representations[ri]),context=graph.ref(representation.args[0]);
        let parent=context;
        if(context.name==="IFCGEOMETRICREPRESENTATIONSUBCONTEXT")parent=graph.ref(context.args[6]);
        const transform=parent.name==="IFCGEOMETRICREPRESENTATIONCONTEXT"?ifcMultiply(graph.axis(parent.args[4]),world):world;
        const items=ifcAggregate(representation.args[3]);
        for(let ii=0;ii<items.length;ii++) {
          if(ii%(control.batchSize!)===0)await ifcCheckpoint(control,"items",ii,items.length);
          const top=graph.ref(items[ii]!);
          const cursor=new IfcRepresentationCursor(graph,[items[ii]!],transform,control.maxDepth!,control.maxValues!);
          for(;;){const represented=await runIfcIoSteps(cursor.nextSteps(),control,'mappings');if(!represented)break;const {item,world:frame}=represented;visitedItems.add(item.id);
          const direct=graph.directStyle(item.id),topStyle=top.id===item.id?direct:graph.directStyle(top.id);
          const disallowed=top.id!==item.id||graph.hasOpening(product.id)||item.name==="IFCCSGSOLID"||item.name==="IFCBOOLEANRESULT"||item.name==="IFCBOOLEANCLIPPINGRESULT";
          currentStyle=undefined;
          if(direct.kind!=="none"||topStyle.kind!=="none") {
            if(disallowed||direct.kind!=="color")diagnostics.push({code:"geometry.style-unsupported",severity:"warning",message:"Only unambiguous directly styled simple items without relational openings have a preview color",entityIds:[product.id,top.id]});
            else currentStyle=direct.rgba;
          }
          if(item.name!=="IFCTRIANGULATEDFACESET"&&graph.indexedColoursFor(item.id).next().value)diagnostics.push({code:"geometry.indexed-colour-unsupported",severity:"warning",message:"Indexed face colors require an unambiguous directly represented triangulated face set",entityIds:[product.id,item.id]});
          if(item.name==='IFCFACETEDBREP'||item.name==='IFCFACETEDBREPWITHVOIDS'){const mesh=await runIfcIoSteps(ifcFacetedBrepSteps(graph,item,frame,scale,remainingValues),control,'facets');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}
          if(item.name==='IFCPOLYGONALFACESET'){const mesh=await runIfcIoSteps(ifcPolygonalFaceSetSteps(graph,item,frame,scale,remainingValues),control,'polygonal');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}
          if(ifcBooleanItem(graph,item)){if(!booleanWork)throw new IfcStepError("geometry.limit","The shared Boolean work grant is exhausted");const result=await booleanWork.evaluate(graph,item,frame,scale,remainingValues,visitedItems);if(result.kind==='empty')diagnostics.push({code:'geometry.empty-boolean',severity:'warning',message:'The regularized Boolean expression is explicitly empty',entityIds:[product.id,item.id]});else await publish({...result.mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'outward');continue;}
          if(item.name==='IFCSWEPTDISKSOLID'){
            try{
              const bent=await runIfcIoSteps(ifcIndexedBentSweepSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,'swept-indexed');
              const mesh=bent??await runIfcIoSteps(ifcStraightSweptDiskSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,'swept-disk');
              await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');
              if(bent)diagnostics.push({code:'geometry.swept-preview',severity:'warning',message:'Bent swept disk is displayed as a sampled surface preview',entityIds:[product.id,item.id]});
            }catch(error){
              scope.rethrowCallerFailure();
              if(!(error instanceof IfcStepError)||error.code==='io.cancelled')throw error;
              diagnostics.push({code:error.code,severity:'warning',message:error.message,entityIds:[product.id,item.id]});
            }
            continue;
          }
          if(item.name==='IFCCSGSOLID'){const mesh=await runIfcIoSteps(ifcCsgSolidSteps(graph,item,frame,scale,captured.curveSampling,remainingValues),control,'csg');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}
          if(item.name==='IFCFACEBASEDSURFACEMODEL'||item.name==='IFCSHELLBASEDSURFACEMODEL'){const steps=item.name==='IFCFACEBASEDSURFACEMODEL'?ifcFaceBasedSurfaceSteps(graph,item,frame,scale,remainingValues):ifcShellBasedSurfaceSteps(graph,item,frame,scale,remainingValues);const mesh=await runIfcIoSteps(steps,control,'surfaces');await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');continue;}
          if(item.name==="IFCREVOLVEDAREASOLID"){angleScale??=await ifcPlaneAngleScale(graph,control);const mesh=await runIfcIoSteps(ifcRevolvedAreaSteps(graph,item,frame,scale,angleScale,captured.curveSampling,remainingValues),control,"revolution");await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,"outward");continue;}
          if(item.name==="IFCFIXEDREFERENCESWEPTAREASOLID"){
            try{
              const mesh=await runIfcIoSteps(ifcFixedReferenceSteps(graph,item,frame,scale,captured.curveSampling,remainingValues,top.id===item.id?representation:undefined),control,"fixed-reference");
              await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,"represented");
            }catch(error){
              scope.rethrowCallerFailure();
              if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
              diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[product.id,item.id]});
            }
            continue;
          }
          if(item.name==="IFCSECTIONEDSOLIDHORIZONTAL"){
            try{
              const mesh=await runIfcIoSteps(ifcHorizontalSectionedSolidSteps(graph,item,frame,scale,captured.curveSampling,remainingValues,top.id===item.id?representation:undefined),control,"sectioned-solid");
              await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,"represented");
            }catch(error){
              scope.rethrowCallerFailure();
              if(!(error instanceof IfcStepError)||error.code==="io.cancelled")throw error;
              diagnostics.push({code:error.code,severity:"warning",message:error.message,entityIds:[product.id,item.id]});
            }
            continue;
          }
          if(item.name==="IFCEXTRUDEDAREASOLID"){
            let composite:{angleScale:number;precision:number;allowRecovery?:boolean;recovery?:{trim:bigint;segment:bigint}}|undefined;
            const profile=graph.ref(item.args[0]);
            if(profile.name==='IFCARBITRARYCLOSEDPROFILEDEF'&&graph.ref(profile.args[2]).name==='IFCCOMPOSITECURVE'){
              if(top.id!==item.id)throw new IfcStepError('geometry.profile-curve','Mapped composite profile precision is not yet resolved');
              ifcGeometryEntity(parent,['IFCGEOMETRICREPRESENTATIONCONTEXT']);
              const precisionValue=await runIfcIoSteps(ifcGeometryFieldSteps(graph,parent,'IFCGEOMETRICREPRESENTATIONCONTEXT','Precision'),control,'profile-precision');
              const precision=ifcNumber(precisionValue);
              if(!(precision>0)||!Number.isFinite(precision))throw new IfcStepError('geometry.profile-precision','Positive declared context precision required');
              angleScale??=await ifcPlaneAngleScale(graph,control);
              composite={angleScale,precision,allowRecovery:true};
            }
            const mesh=await runIfcIoSteps(ifcExtrudedAreaSteps(graph,item,frame,scale,captured.curveSampling,remainingValues,composite),control,"extrusions");await publish({...mesh,entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');
            if(composite?.recovery)diagnostics.push({code:'geometry.profile-orientation-recovered',severity:'warning',message:'Preview uses the unique closed traversal for conflicting authored trim and segment directions.',entityIds:[product.id,composite.recovery.trim,composite.recovery.segment]});
            continue;}
          if(item.name!=="IFCTRIANGULATEDFACESET") {
            if(item.name==="IFCADVANCEDBREP"&&remainingAdvancedNodes>0){
              const result=await runIfcIoSteps(inspectAdvancedBoundarySteps(id=>graph.lookup(id),item.id,{maxNodes:remainingAdvancedNodes,signal:control.signal}),control,'advanced-boundary-inspection');
              remainingAdvancedNodes-=result.visited;
              if(result.complete){
                const declared=result.findings.filter(f=>f.kind==='declared-self-intersection'),dimensional=result.findings.filter(f=>f.kind==='two-dimensional-controls');
                if(declared.length)diagnostics.push({code:'geometry.advanced-declared-self-intersection',severity:'warning',message:'A B-spline boundary is declared self-intersecting; its shape has not been validated.',entityIds:[product.id,item.id,...declared.flatMap(f=>[f.edgeId,f.curveId])]});
                if(dimensional.length)diagnostics.push({code:'geometry.advanced-2d-control-boundary',severity:'warning',message:'A B-spline boundary uses 2D control points with 3D edge vertices; a validated mapping is required.',entityIds:[product.id,item.id,...dimensional.flatMap(f=>[f.edgeId,f.curveId])]});
                const polylines=result.findings.filter(f=>f.kind==='two-dimensional-polyline');
                if(polylines.length)diagnostics.push({code:'geometry.advanced-2d-polyline-boundary',severity:'warning',message:"A boundary polyline uses 2D points with 3D edge vertices. The preview needs a verified mapping between them.",entityIds:[product.id,item.id,...polylines.flatMap(f=>[f.edgeId,f.curveId])]});
              }
            }
            diagnostics.push({code:"geometry.unsupported-item",severity:"warning",message:`${item.name} requires an explicit evaluator`,entityIds:[product.id,item.id]});continue;
          }
          const work=await runIfcIoSteps(IfcTriangulatedFaceWork.captureSteps(graph,item,frame,scale,remainingValues),control,'triangulation-source');
          const requireSolid = !validatedTriangulatedSources.has(item.id);
          let mesh:Pick<IfcTriangleMesh,'positions'|'indices'|'normals'|'normalIndices'>;
          if(work.directWriterEligible()){
            const writer=work.writerSession(ifcArrayMeshWriterFactory(remainingValues));
            try{
              await runIfcIoSteps(writer.vertices(),control,'vertices');
              await runIfcIoSteps(writer.normals(),control,'triangulation-normals');
              await runIfcIoSteps(writer.pn(),control,'pn-indices');
              await runIfcIoSteps(writer.triangles(),control,'triangles');
              await runIfcIoSteps(writer.validation(requireSolid),control,'triangulation-validation');
              mesh=writer.finish();
            }finally{writer.close();}
          }else{
            await runIfcIoSteps(work.verticesSteps(),control,'vertices');
            await runIfcIoSteps(work.normalsSteps(),control,'triangulation-normals');
            await runIfcIoSteps(work.pnSteps(),control,'pn-indices');
            await runIfcIoSteps(work.trianglesSteps(),control,'triangles');
            try{await runIfcIoSteps(work.validationSteps(requireSolid),control,'triangulation-validation');}catch(error){
              scope.rethrowCallerFailure();if(!(error instanceof Error)||error.message!=='boolean-degenerate-triangle'||graph.textureMapsFor(item.id).next().value||graph.indexedColoursFor(item.id).next().value)throw error;
              let repaired=await runIfcIoSteps(work.repairExactSeamsSteps(),control,'triangulation-repair');if(!repaired&&item.args[0]?.kind==='reference'&&graph.hasOwnedCoordinates(item.args[0].value))repaired=await runIfcIoSteps(work.repairExactSeamsSteps(true),control,'triangulation-repair');if(!repaired)throw error;
              diagnostics.push({code:'geometry.repaired-triangulation',severity:'warning',message:`Preview omitted ${repaired.removed} exact zero-area faces and split ${repaired.split} adjacent faces after manifold verification`,entityIds:[product.id,item.id]});
            }
            mesh=work.mesh();
          }
          validatedTriangulatedSources.add(item.id);
          const color=await runIfcIoSteps(ifcIndexedFaceColoursSteps(graph,item,mesh.indices.length/3,remainingValues-(mesh.positions.length*3+mesh.indices.length+(mesh.normals?.length??0)*3+(mesh.normalIndices?.length??0)),!disallowed&&direct.kind==="none"&&topStyle.kind==="none"),control,"indexed-colours");
          if(color.kind==="unsupported")diagnostics.push({code:"geometry.indexed-colour-unsupported",severity:"warning",message:"Indexed face colors are ambiguous, unsupported, invalid or exceed the value grant",entityIds:[product.id,item.id]});
          await publish({...mesh,...color.kind==="colors"?{faceRgba:color.faceRgba}:{},entityId:item.id,productId:product.id,name:ifcText(product.args[2])},frame,'represented');}
        }
        await ifcCheckpoint(control,"items",items.length,items.length);
      }
      await ifcCheckpoint(control,"representations",representations.length,representations.length);
    } catch(error) {
      scope.rethrowCallerFailure();
      if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;
      if(product.name==='IFCSPACE'&&error instanceof IfcStepError&&error.code==='geometry.profile-closure')diagnostics.push({code:'geometry.open-space-profile',severity:'warning',message:'An open space profile polyline prevents this geometry from being previewed.',entityIds:[product.id]});
      diagnostics.push({code:"geometry.unsupported-product",severity:"error",message:String(error),entityIds:[product.id]});
    }
  }
  const unbound:bigint[]=[];
  for(let index=0;index<snapshot.entities.length;index++){if(index%(control.batchSize!)===0)await ifcCheckpoint(control,"geometry-unbound",index,snapshot.entities.length);const entity=snapshot.entities[index]!;if(geometryItemNames.has(entity.name)&&!visitedItems.has(entity.id))unbound.push(entity.id);}
  await ifcCheckpoint(control,"geometry-unbound",snapshot.entities.length,snapshot.entities.length);
  if(unbound.length)diagnostics.push({code:"geometry.unbound-item",severity:"warning",message:"Unbound geometry items have no product placement",entityIds:unbound});
  await ifcCheckpoint(control,"geometry",snapshot.entities.length,snapshot.entities.length);
  return {artifact:meshes,fidelity:diagnostics.length?"partial":"geometry",diagnostics};
  }finally{booleanWork?.close();}
}
