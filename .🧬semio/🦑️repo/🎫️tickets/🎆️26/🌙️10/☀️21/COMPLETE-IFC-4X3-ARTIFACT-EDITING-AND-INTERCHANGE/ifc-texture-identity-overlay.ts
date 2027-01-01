/** 🔬 Tests exact authored texture identity through the existing STEP reader and composition. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
export const sourceFile=resolve(root,"🚪️io/texture-compose.ts");

const identity=String.raw`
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
type OwnedTextureScales=ReadonlyMap<bigint,number>;
const emptyTextureScales:OwnedTextureScales=new Map();
const textureStepLimit=4*1024*1024;
type TextureTransformCandidate={id:bigint;axis1:bigint|undefined;axis2:bigint|undefined;origin:bigint;scale:number};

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
 if(!matching(x,"IFCDIRECTION",1,0,true)||!matching(y,"IFCDIRECTION",0,1,true)||
    !matching(origin,"IFCCARTESIANPOINT",0,0))return;
 const factor=scale.kind==="unset"?1:ifcNumber(scale);
 if(!Number.isSafeInteger(factor)||factor<1||factor>64)return;
 return{id,axis1:x?.kind==="reference"?x.value:undefined,axis2:y?.kind==="reference"?y.value:undefined,origin:origin.value,scale:factor};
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

function sourceTextureScale(candidate:TextureTransformCandidate,records:ReadonlyMap<bigint,TransformRecord>,allowRepeat:boolean):number|undefined{
 const operator=records.get(candidate.id);
 if(operator?.name!=="IFCCARTESIANTRANSFORMATIONOPERATOR2D")return;
 const [x,y,origin,authored]=operator.tokens;
 const matches=(token:string|undefined,id:bigint|undefined)=>
  id===undefined?token==="$":!!token&&/^#[0-9]{1,20}$/u.test(token)&&BigInt(token.slice(1))===id;
 const vector=(id:bigint,name:string,x:0|1,y:0|1)=>{
  const raw=records.get(id);
  return raw?.name===name&&identityDecimal(raw.tokens[0]!,x)&&identityDecimal(raw.tokens[1]!,y);
 };
 if(!matches(x,candidate.axis1)||!matches(y,candidate.axis2)||!matches(origin,candidate.origin)||
    candidate.axis1!==undefined&&!vector(candidate.axis1,"IFCDIRECTION",1,0)||
    candidate.axis2!==undefined&&!vector(candidate.axis2,"IFCDIRECTION",0,1)||
    !vector(candidate.origin,"IFCCARTESIANPOINT",0,0))return;
 const factor=authored==="$"?1:integralTextureScale(authored??"");
 if(factor===candidate.scale&&(factor===1||allowRepeat))return factor;
}

/** 🪪 Captures only candidate texture operator rows in one scan, bound to the current geometry graph. */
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
  const result=new Map<bigint,number>();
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
 if(surface?.name!=="IFCSURFACESTYLE"||side?.kind!=="enum"||side.value!=="BOTH")return;
 const id=textures?.kind==="aggregate"&&textures.value.length===1?textures.value[0]:undefined;
 const texture=id?.kind==="reference"?graph.lookup(id.value):undefined;
 const operator=texture?.name==="IFCPIXELTEXTURE"?texture.args[3]:undefined;
 return operator?.kind==="reference"?operator.value:undefined;
}

/** 🎛️ Binds a batch of source-backed texture transforms to an already captured current graph. */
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

/** 🖼️ Composes from the same bounded native STEP source that owns the lexical proof. */
export async function composeIfcTextureFromOwnedStep(source:string,itemId:bigint,mapId:bigint,control:IfcGeometryControl={},allowRepeat=false):Promise<IfcExchangeOutcome<IfcDirectTexturePayload>>{
 if(source.length>textureStepLimit||new TextEncoder().encode(source).length>textureStepLimit)throw new IfcStepError("texture.source-limit","Texture identity source exceeds its grant");
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;
 const snapshot=await scope.run(()=>parseIfc4x3Step(source,control));
 const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));
 if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};
 const compose=await makeIfcTextureSourceComposer(admitted.artifact,[mapId],source,control,allowRepeat);
 return scope.run(()=>compose(itemId,mapId,control));
}

`;

/** 🧩 Returns the virtual ordinary source with the existing snapshot-only route intact. */
export function textureIdentitySource():string{
 let body=readFileSync(sourceFile,"utf8");
 const replace=(before:string,after:string)=>{assert.equal(body.split(before).length,2,before);body=body.replace(before,()=>after);};
 replace('import type {IfcSnapshot}', 'import type {IfcSnapshot,IfcValue}');
 replace('import {IfcStepError,ifcCheckpoint} from "./step.ts";','import {IfcStepError,ifcCheckpoint,ifcNumber,parseIfc4x3Step} from "./step.ts";\nimport {IfcStepReader} from "./step-reader.ts";\nimport {prepareIfcStepSource} from "./step-source.ts";');
 const anchor='export async function composeIfc4x3TextureFromGraph(graph:IfcGeometryGraph,itemId:bigint,mapId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcDirectTexturePayload>>{';
 replace(anchor,identity+"\n"+anchor+"\n return composeChecked(graph,itemId,mapId,control);\n}\nasync function composeChecked(graph:IfcGeometryGraph,itemId:bigint,mapId:bigint,control:IfcGeometryControl,scales:OwnedTextureScales=emptyTextureScales):Promise<IfcExchangeOutcome<IfcDirectTexturePayload>>{");
 replace("if(uv.artifact.transformId!==undefined)return","const authoredScale=uv.artifact.transformId===undefined?1:scales.get(uv.artifact.transformId)??false;\n if(authoredScale===false)return");
 replace(" try{\n  const styled=[];"," if(authoredScale!==1&&(!pixels.artifact.repeatS||!pixels.artifact.repeatT))return{fidelity:\"unsupported\",diagnostics:[{code:\"texture.transform-unsupported\",severity:\"warning\",message:\"Scaled texture preview requires both authored repeat flags\",entityIds:[mapId]}]};\n try{\n  const styled=[];");
 replace("entityIds:[mapId,uv.artifact.transformId]", "entityIds:[mapId,uv.artifact.transformId!]");
 replace("positionIndices:number[]}","positionIndices:number[];repeatBoth?:true}");
 replace("positionIndices:uv.artifact.positionIndices},fidelity:","positionIndices:uv.artifact.positionIndices,...authoredScale===1?{}:{repeatBoth:true}},fidelity:");
 replace("cornerUV.push([value[0],value[1]])","cornerUV.push([value[0]*authoredScale,value[1]*authoredScale])");
 return body;
}

export async function installTextureIdentityOverlay(){
 const body=textureIdentitySource();
 plugin({name:"ifc-texture-identity-source",setup(builder){
  builder.onLoad({filter:/[/\\]texture-compose\.ts$/u},({path})=>{
   assert.equal(path,sourceFile);
   return{contents:body,loader:"ts"};
  });
 }});
 return import(pathToFileURL(sourceFile).href) as Promise<{
   makeIfcTextureSourceComposer: (graph:unknown,maps:readonly bigint[],source:string|(()=>Promise<string|undefined>),control?:unknown,allowRepeat?:boolean,changedRecords?:ReadonlySet<bigint>)=>Promise<(item:bigint,map:bigint)=>Promise<{artifact?:unknown;diagnostics:{code:string}[]}>>
   composeIfcTextureFromOwnedStep: (source:string,item:bigint,map:bigint,control?:unknown,allowRepeat?:boolean)=>Promise<{artifact?:unknown;diagnostics:{code:string}[]}>
 }>;
}
