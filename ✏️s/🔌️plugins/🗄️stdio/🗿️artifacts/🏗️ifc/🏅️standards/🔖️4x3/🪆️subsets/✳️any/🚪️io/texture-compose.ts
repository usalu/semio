/** 🖼️ Explicit no-transform direct IFC texture payload for renderer consumers. */
import type {IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {IfcGeometryGraph,ifcAggregate,type IfcExchangeOutcome} from "./geometry.ts";
import {captureIfcGeometryControl,type IfcGeometryControl} from "./geometry/control.ts";
import {captureIfcIoControlScope} from "./control.ts";
import {IfcStepError,ifcCheckpoint,ifcNumber,parseIfc4x3Step} from "./step.ts";
import {IfcStepReader} from "./step-reader.ts";
import {prepareIfcStepSource} from "./step-source.ts";
import {ifcGeometryEntity} from "./geometry/source.ts";
import {decodeIfc4x3PixelTextureFromGraph} from "./pixel-texture.ts";
import {discoverIfc4x3TextureMapsFromGraph} from "./texture-discovery.ts";
import {decodeIfc4x3IndexedTextureMapFromGraph} from "./indexed-uv.ts";
export interface IfcDirectTexturePayload {itemId:bigint;mapId:bigint;textureId:bigint;width:number;height:number;rgba:Uint8Array;repeatS:boolean;repeatT:boolean;rowOrigin:"bottom-left";cornerUV:[number,number][];positionIndices:number[];repeatBoth?:true;surfaceSide?:"positive"|"negative"}
/** 🎨 Compose one direct textured surface using its authored side and no inferred transform. */
export async function composeIfc4x3Texture(snapshot:IfcSnapshot,itemId:bigint,mapId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcDirectTexturePayload>>{
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};return scope.run(()=>composeIfc4x3TextureFromGraph(admitted.artifact!,itemId,mapId,control));
}
/** 🧵️ Compose from one already admitted graph index. */

function identityDecimal(token:string, expected:0|1):boolean{
 if(token.length>64)return false;
 const match=/^([+-]?)([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/u.exec(token);
 if(!match)return false;
 const digits=(match[2]!+match[3]!).replace(/^0+/u,"");
 if(expected===0)return digits.length===0;
 if(match[1]==="-"||!/^10*$/u.test(digits))return false;
 const power=Number(match[4]??0)-match[3]!.length;
 return Number.isSafeInteger(power)&&power===1-digits.length;
}

function integralTextureScale(token:string):number|undefined{
 if(token.length>64)return;
 const match=/^\+?([0-9]+)\.([0-9]*)(?:[Ee]([+-]?[0-9]+))?$/u.exec(token);
 if(!match)return;
 const power=Number(match[3]??0)-match[2]!.length;
 if(!Number.isSafeInteger(power)||Math.abs(power)>64)return;
 const coefficient=BigInt(match[1]!+match[2]!);
 const unit=10n**BigInt(Math.abs(power));
 if(power<0&&coefficient%unit!==0n)return;
 const result=power<0?coefficient/unit:coefficient*unit;
 if(result>=1n&&result<=64n)return Number(result);
}

type TransformRecord={name:string;tokens:readonly string[]};
type OwnedTextureScales=ReadonlyMap<bigint,{scale:number;turn:number}>;
const emptyTextureScales:OwnedTextureScales=new Map();
const textureStepLimit=4*1024*1024;
type TextureTransformCandidate={id:bigint;axis1:bigint|undefined;axis2:bigint|undefined;origin:bigint;scale:number;turn:number};

function textureTransformCandidate(graph:IfcGeometryGraph,id:bigint):TextureTransformCandidate|undefined{
 const operator=graph.lookup(id);
 if(!operator||operator.name!=="IFCCARTESIANTRANSFORMATIONOPERATOR2D"||operator.complex?.length||operator.args.length!==4)return;
 const [x,y,origin,scale]=operator.args;
 if(!scale||scale.kind!=="unset"&&scale.kind!=="real"||origin?.kind!=="reference")return;
 const matching=(value:IfcValue|undefined,name:string,x:number,y:number,optional=false)=>{
  if(value?.kind==="unset")return optional;
  if(value?.kind!=="reference")return false;
  const entity=graph.lookup(value.value),coords=entity?.args[0];
  return entity?.name===name&&!entity.complex?.length&&entity.args.length===1&&coords?.kind==="aggregate"&&
    coords.value.length===2&&coords.value.every((v,i)=>v.kind==="real"&&ifcNumber(v)===(i?y:x));
 };
 let turn=0;
 if(!matching(x,"IFCDIRECTION",1,0,true)||!matching(y,"IFCDIRECTION",0,1,true)){
  if(matching(x,"IFCDIRECTION",0,1)&&matching(y,"IFCDIRECTION",-1,0))turn=1;
  else if(matching(x,"IFCDIRECTION",-1,0)&&matching(y,"IFCDIRECTION",0,-1))turn=2;
  else if(matching(x,"IFCDIRECTION",0,-1)&&matching(y,"IFCDIRECTION",1,0))turn=3;
  else return;
 }
 if(!matching(origin,"IFCCARTESIANPOINT",0,0))return;
 const factor=scale.kind==="unset"?1:ifcNumber(scale);
 if(!Number.isSafeInteger(factor)||factor<1||factor>64)return;
 return{id,axis1:x?.kind==="reference"?x.value:undefined,axis2:y?.kind==="reference"?y.value:undefined,origin:origin.value,scale:factor,turn};
}

async function textureSourceRecords(source:string,targets:ReadonlySet<bigint>,control:IfcGeometryControl):Promise<Map<bigint,TransformRecord>>{
 const reader=new IfcStepReader(await prepareIfcStepSource(source,control),control);
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const header of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){
  const name=await reader.word();if(name!==header)reader.fail("step.header","Unexpected texture source header");
  await reader.args();await reader.take(";");
 }
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");
 const records=new Map<bigint,TransformRecord>(),seen=new Set<bigint>();
 const field=async()=>{
  await reader.skip();const from=reader.at;
  await reader.value(0);
  return reader.at-from<=65?reader.text.slice(from,reader.at):"";
 };
 while(!await reader.is("ENDSEC")){
  const id=await reader.id();await reader.take("=");
  if(!targets.has(id)){await reader.skipStatementTail("texture-transform-source");continue;}
  if(seen.has(id))reader.fail("step.duplicate-id","Duplicate texture transform source");
  seen.add(id);
  if(await reader.is("(")){await reader.skipStatementTail("texture-transform-source");continue;}
  const name=await reader.word(),operator=name==="IFCCARTESIANTRANSFORMATIONOPERATOR2D";
  if(!operator&&name!=="IFCCARTESIANPOINT"&&name!=="IFCDIRECTION"){await reader.skipStatementTail("texture-transform-source");continue;}
  await reader.take("(");
  if(!operator)await reader.take("(");
  const tokens:string[]=[];
  for(let i=0;i<(operator?4:2);i++){if(i)await reader.take(",");tokens.push(await field());}
  if(!operator)await reader.take(")");
  await reader.take(")");await reader.take(";");
  records.set(id,{name,tokens});
 }
 control.signal?.throwIfAborted();
 return records;
}

function sourceTextureScale(candidate:TextureTransformCandidate,records:ReadonlyMap<bigint,TransformRecord>,allowRepeat:boolean):{scale:number;turn:number}|undefined{
 const operator=records.get(candidate.id);
 if(operator?.name!=="IFCCARTESIANTRANSFORMATIONOPERATOR2D")return;
 const [x,y,origin,authored]=operator.tokens;
 const matches=(token:string|undefined,id:bigint|undefined)=>
  id===undefined?token==="$":!!token&&/^#[0-9]{1,20}$/u.test(token)&&BigInt(token.slice(1))===id;
 const exact=(token:string,value:number)=>value===-1?token.startsWith("-")&&identityDecimal(token.slice(1),1):identityDecimal(token,value as 0|1);
 const vector=(id:bigint,name:string,x:number,y:number)=>{
  const raw=records.get(id);
  return raw?.name===name&&exact(raw.tokens[0]!,x)&&exact(raw.tokens[1]!,y);
 };
 const directions=[[1,0,0,1],[0,1,-1,0],[-1,0,0,-1],[0,-1,1,0]][candidate.turn]!;
 if(!matches(x,candidate.axis1)||!matches(y,candidate.axis2)||!matches(origin,candidate.origin)||
    candidate.turn!==0&&(candidate.axis1===undefined||candidate.axis2===undefined)||
    candidate.axis1!==undefined&&!vector(candidate.axis1,"IFCDIRECTION",directions[0]!,directions[1]!)||
    candidate.axis2!==undefined&&!vector(candidate.axis2,"IFCDIRECTION",directions[2]!,directions[3]!)||
    !vector(candidate.origin,"IFCCARTESIANPOINT",0,0))return;
 const factor=authored==="$"?1:integralTextureScale(authored??"");
 if(factor===candidate.scale&&(factor===1&&candidate.turn===0||allowRepeat))return {scale:factor,turn:candidate.turn};
}

/** \u{1faaa} Captures only candidate texture operator rows in one scan, bound to the current geometry graph. */
async function captureTextureScales(graph:IfcGeometryGraph,ids:ReadonlySet<bigint>,source:string,control:IfcGeometryControl,allowRepeat:boolean,changedRecords?:ReadonlySet<bigint>):Promise<OwnedTextureScales>{
 if(!ids.size||ids.size>16||source.length>textureStepLimit||new TextEncoder().encode(source).length>textureStepLimit)return emptyTextureScales;
 const candidates:TextureTransformCandidate[]=[],targets=new Set<bigint>();
 for(const id of ids){
  const candidate=textureTransformCandidate(graph,id);
  if(!candidate)continue;
  if([candidate.id,candidate.origin,candidate.axis1,candidate.axis2].some(id=>id!==undefined&&changedRecords?.has(id)))continue;
  candidates.push(candidate);targets.add(id);targets.add(candidate.origin);
  if(candidate.axis1!==undefined)targets.add(candidate.axis1);
  if(candidate.axis2!==undefined)targets.add(candidate.axis2);
 }
 if(!targets.size)return emptyTextureScales;
 const scope=captureIfcIoControlScope(control);
 try{
  const records=await scope.run(()=>textureSourceRecords(source,targets,scope.control));
  const result=new Map<bigint,{scale:number;turn:number}>();
  for(const candidate of candidates){
   const scale=sourceTextureScale(candidate,records,allowRepeat);
   if(scale!==undefined)result.set(candidate.id,scale);
  }
  return result;
 }catch(error){
  scope.rethrowCallerFailure();control.signal?.throwIfAborted();
  if(error instanceof IfcStepError&&error.code!=="io.cancelled")return emptyTextureScales;
  throw error;
 }
}

function textureTransformForMap(graph:IfcGeometryGraph,mapId:bigint):bigint|undefined{
 const mapping=graph.lookup(mapId),textures=mapping?.args[0],target=mapping?.args[1];
 if(target?.kind!=="reference")return;
 const bindings=graph.styledItemsFor(target.value),binding=bindings.next().value;
 const styles=binding?.name==="IFCSTYLEDITEM"?binding.args[1]:undefined;
 const style=styles?.kind==="aggregate"&&styles.value.length===1?styles.value[0]:undefined;
 if(style?.kind!=="reference"||!bindings.next().done)return;
 const surface=graph.lookup(style.value),side=surface?.args[1];
 if(surface?.name!=="IFCSURFACESTYLE"||side?.kind!=="enum"||!["BOTH","POSITIVE","NEGATIVE"].includes(side.value))return;
 const id=textures?.kind==="aggregate"&&textures.value.length===1?textures.value[0]:undefined;
 const texture=id?.kind==="reference"?graph.lookup(id.value):undefined;
 const operator=texture?.name==="IFCPIXELTEXTURE"?texture.args[3]:undefined;
 return operator?.kind==="reference"?operator.value:undefined;
}

/** \u{1f39b}\uFE0F Binds a batch of source-backed texture transforms to an already captured current graph. */
export async function makeIfcTextureSourceComposer(graph:IfcGeometryGraph,mapIds:readonly bigint[],source:string|(()=>Promise<string|undefined>),control:IfcGeometryControl={},allowRepeat=false,changedRecords?:ReadonlySet<bigint>){
 const ids=new Set<bigint>();
 if(mapIds.length<=16)for(const mapId of mapIds){
  const id=textureTransformForMap(graph,mapId);
  if(id!==undefined)ids.add(id);
 }
 const text=ids.size?(typeof source==="string"?source:await source()):undefined;
 control.signal?.throwIfAborted();
 const scales=text===undefined?emptyTextureScales:await captureTextureScales(graph,ids,text,control,allowRepeat,changedRecords);
 return (itemId:bigint,mapId:bigint,request:IfcGeometryControl=control)=>composeChecked(graph,itemId,mapId,request,scales);
}

/** \u{1f5bc}\uFE0F Composes from the same bounded native STEP source that owns the lexical proof. */
export async function composeIfcTextureFromOwnedStep(source:string,itemId:bigint,mapId:bigint,control:IfcGeometryControl={},allowRepeat=false):Promise<IfcExchangeOutcome<IfcDirectTexturePayload>>{
 if(source.length>textureStepLimit||new TextEncoder().encode(source).length>textureStepLimit)throw new IfcStepError("texture.source-limit","Texture identity source exceeds its grant");
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;
 const snapshot=await scope.run(()=>parseIfc4x3Step(source,control));
 const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));
 if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};
 const compose=await makeIfcTextureSourceComposer(admitted.artifact,[mapId],source,control,allowRepeat);
 return scope.run(()=>compose(itemId,mapId,control));
}


export async function composeIfc4x3TextureFromGraph(graph:IfcGeometryGraph,itemId:bigint,mapId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcDirectTexturePayload>>{
 return composeChecked(graph,itemId,mapId,control);
}
async function composeChecked(graph:IfcGeometryGraph,itemId:bigint,mapId:bigint,control:IfcGeometryControl,scales:OwnedTextureScales=emptyTextureScales):Promise<IfcExchangeOutcome<IfcDirectTexturePayload>>{
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;
 const uv=await scope.run(()=>decodeIfc4x3IndexedTextureMapFromGraph(graph,mapId,control));if(!uv.artifact)return{fidelity:uv.fidelity,diagnostics:uv.diagnostics};if(uv.artifact.targetId!==itemId)return{fidelity:"unsupported",diagnostics:[{code:"texture.target-mismatch",severity:"error",message:"Texture map targets another item",entityIds:[itemId,mapId]}]};
 const authored=uv.artifact.transformId===undefined?{scale:1,turn:0}:scales.get(uv.artifact.transformId)??false;
 const authoredScale=authored===false?false:authored.scale,turn=authored===false?0:authored.turn;
 if(authoredScale===false)return{fidelity:"unsupported",diagnostics:[{code:"texture.transform-unsupported",severity:"warning",message:"Texture transforms are not applied by this composition route",entityIds:[mapId,uv.artifact.transformId!]}]};
 const pixels=await scope.run(()=>decodeIfc4x3PixelTextureFromGraph(graph,uv.artifact!.textureId,control));if(!pixels.artifact)return{fidelity:pixels.fidelity,diagnostics:pixels.diagnostics};
 if((authoredScale!==1||turn!==0)&&(!pixels.artifact.repeatS||!pixels.artifact.repeatT))return{fidelity:"unsupported",diagnostics:[{code:"texture.transform-unsupported",severity:"warning",message:"Scaled texture preview requires both authored repeat flags",entityIds:[mapId]}]};
 try{
  const styled=[];for(const entity of graph.styledItemsFor(itemId)){styled.push(entity);if(styled.length>1)break;}
  if(styled.length!==1)throw new IfcStepError("texture.binding","Exactly one direct styled item is required");const item=styled[0]!;ifcGeometryEntity(item,["IFCSTYLEDITEM"]);const styles=ifcAggregate(item.args[1]);if(styles.length!==1)throw new IfcStepError("texture.binding","Exactly one direct surface style is required");const surface=graph.ref(styles[0]);ifcGeometryEntity(surface,["IFCSURFACESTYLE"]);const side=surface.args[1];if(side?.kind!=="enum"||!["BOTH","POSITIVE","NEGATIVE"].includes(side.value))throw new IfcStepError("texture.binding","A declared surface style side is required");const surfaceSide=side.value==="POSITIVE"?"positive":side.value==="NEGATIVE"?"negative":undefined;
  const elements=ifcAggregate(surface.args[2]).map(v=>graph.ref(v)),textureStyles=elements.filter(v=>v.name==="IFCSURFACESTYLEWITHTEXTURES");if(textureStyles.length!==1)throw new IfcStepError("texture.binding","Exactly one texture style is required");const style=textureStyles[0]!;ifcGeometryEntity(style,["IFCSURFACESTYLEWITHTEXTURES"]);const textures=ifcAggregate(style.args[0]);if(textures.length!==1||textures[0]?.kind!=="reference"||textures[0].value!==pixels.artifact.textureId)throw new IfcStepError("texture.binding","Style and texture map must reference the same single texture");
  const amount=uv.artifact.indices.length*3+pixels.artifact.rgba.length;if(!Number.isSafeInteger(amount)||amount>control.maxValues!)throw new IfcStepError("texture.limit","Combined texture payload exceeds its grant");const cornerUV:[number,number][]=[];for(let i=0;i<uv.artifact.indices.length;i++){if(i%(control.batchSize!)===0)await ifcCheckpoint(control,"texture-corners",i,uv.artifact.indices.length);const value=uv.artifact.coordinates[uv.artifact.indices[i]!]!;const u=value[0]*authoredScale,v=value[1]*authoredScale;cornerUV.push(turn===1?[-v,u]:turn===2?[-u,-v]:turn===3?[v,-u]:[u,v]);}await ifcCheckpoint(control,"texture-corners",cornerUV.length,cornerUV.length);
  return{artifact:{itemId,mapId,textureId:pixels.artifact.textureId,width:pixels.artifact.width,height:pixels.artifact.height,rgba:pixels.artifact.rgba,repeatS:pixels.artifact.repeatS,repeatT:pixels.artifact.repeatT,rowOrigin:"bottom-left",cornerUV,positionIndices:uv.artifact.positionIndices,...(surfaceSide?{surfaceSide}:{}),...authoredScale===1&&turn===0?{}:{repeatBoth:true}},fidelity:"partial",diagnostics:[{code:"texture.color-space-unresolved",severity:"warning",message:"Raw RGBA and IFC UVs; color-space and filtering are not specified by this payload",entityIds:[itemId,mapId]}]};
 }catch(error){scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;return{fidelity:"unsupported",diagnostics:[{code:"texture.binding-unsupported",severity:"error",message:String(error),entityIds:[itemId,mapId]}]};}
}

/** 🧺 Compose a bounded item set atomically using one admitted immutable graph. */
export async function composeIfc4x3TexturesForItems(snapshot:IfcSnapshot,itemIds:readonly bigint[],control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcDirectTexturePayload[]>>{
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;if(itemIds.length>4096||itemIds.length>control.maxValues!)throw new IfcStepError("texture.limit","Item list exceeds the 4096-item or original value grant");const ids=Array.from(itemIds),admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};const graph=admitted.artifact;
 const discovered=await scope.run(()=>discoverIfc4x3TextureMapsFromGraph(graph,ids,control));if(!discovered.artifact)return{fidelity:discovered.fidelity,diagnostics:discovered.diagnostics};const payloads:IfcDirectTexturePayload[]=[],diagnostics:IfcExchangeOutcome<IfcDirectTexturePayload[]>["diagnostics"]=[];let remaining=control.maxValues!;
 for(const row of discovered.artifact){if(row.mapId===undefined)continue;if(remaining<=0)return{fidelity:"unsupported",diagnostics:[{code:"texture.limit",severity:"error",message:"Combined texture outputs exceed the request grant",entityIds:[row.itemId]}]};const itemControl={...control,maxValues:remaining};const result=await scope.run(()=>composeIfc4x3TextureFromGraph(graph,row.itemId,row.mapId!,itemControl));if(!result.artifact)return{fidelity:result.fidelity,diagnostics:result.diagnostics};const size=result.artifact.rgba.length+result.artifact.cornerUV.length*2+result.artifact.positionIndices.length;if(!Number.isSafeInteger(size)||size>remaining)return{fidelity:"unsupported",diagnostics:[{code:"texture.limit",severity:"error",message:"Combined texture outputs exceed the request grant",entityIds:[row.itemId]}]};remaining-=size;payloads.push(result.artifact);diagnostics.push(...result.diagnostics);}
 return{artifact:payloads,fidelity:"partial",diagnostics};
}
