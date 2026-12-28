/** 🖼️ Bounded raw IFC pixel texture admission, independent of UV mapping and rendering. */
import type {IfcSnapshot,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
import {IfcGeometryGraph,ifcAggregate,type IfcExchangeOutcome} from "./geometry.ts";
import {captureIfcGeometryControl,type IfcGeometryControl} from "./geometry/control.ts";
import {captureIfcIoControlScope} from "./control.ts";
import {IfcStepError,ifcCheckpoint} from "./step.ts";
import {ifcGeometryEntity} from "./geometry/source.ts";
export interface IfcPixelTexturePayload {textureId:bigint;width:number;height:number;components:4;rgba:Uint8Array;repeatS:boolean;repeatT:boolean;transformId?:bigint}
const MAX_PIXEL_BYTES=16*1024*1024;
/** 🧾️ Admit byte-aligned RGBA DIFFUSE pixels while preserving any unprocessed transform identity. */
export async function decodeIfc4x3PixelTexture(snapshot:IfcSnapshot,textureId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcPixelTexturePayload>>{
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;const admitted=await scope.run(()=>IfcGeometryGraph.capture(snapshot,control));if(!admitted.artifact)return{fidelity:admitted.fidelity,diagnostics:admitted.diagnostics};return scope.run(()=>decodeIfc4x3PixelTextureFromGraph(admitted.artifact!,textureId,control));
}
/** 🧵️ Evaluate against an already admitted immutable graph. */
export async function decodeIfc4x3PixelTextureFromGraph(graph:IfcGeometryGraph,textureId:bigint,control:IfcGeometryControl={}):Promise<IfcExchangeOutcome<IfcPixelTexturePayload>>{
 const captured=captureIfcGeometryControl(control),scope=captureIfcIoControlScope(captured);control=scope.control;
 try{
  const row=graph.lookup(textureId);if(!row)throw new IfcStepError("texture.reference","Pixel texture entity is missing");ifcGeometryEntity(row,["IFCPIXELTEXTURE"]);
  const flag=(value:IfcValue|undefined)=>{if(value?.kind!=="enum"||(value.value!=="T"&&value.value!=="F"))throw new IfcStepError("texture.flag","Texture repeat flags must be BOOLEAN");return value.value==="T";};
  const integer=(value:IfcValue|undefined)=>{if(value?.kind!=="integer"||value.value<1n||value.value>BigInt(Number.MAX_SAFE_INTEGER))throw new IfcStepError("texture.size","Positive integral texture dimensions are required");return Number(value.value);};
  const repeatS=flag(row.args[0]),repeatT=flag(row.args[1]);if(row.args[2]?.kind!=="string"||row.args[2].value!=="DIFFUSE")throw new IfcStepError("texture.mode","Only DIFFUSE pixel textures are admitted");
  const transform=row.args[3];let transformId:bigint|undefined;if(transform?.kind==="reference"){const target=graph.lookup(transform.value);if(!target||!ifcIsSubtype(target.name,"IFCCARTESIANTRANSFORMATIONOPERATOR2D"))throw new IfcStepError("texture.transform","Declared 2D texture transform required");transformId=target.id;}else if(transform?.kind!=="unset")throw new IfcStepError("texture.transform","Unsupported texture transform");
  if(row.args[4]?.kind!=="unset")throw new IfcStepError("texture.parameters","Texture parameters are unsupported");const width=integer(row.args[5]),height=integer(row.args[6]),components=integer(row.args[7]);if(components!==4)throw new IfcStepError("texture.components","Only four component RGBA pixels are admitted");
  const count=width*height,bytes=count*4;if(!Number.isSafeInteger(bytes)||bytes>MAX_PIXEL_BYTES||bytes>control.maxValues!)throw new IfcStepError("texture.limit","Pixel payload exceeds its byte grant");const pixels=ifcAggregate(row.args[8]);if(pixels.length!==count)throw new IfcStepError("texture.count","Pixel count must equal width times height");
  const rgba=new Uint8Array(bytes);for(let i=0;i<count;i++){if(i%(control.batchSize!)===0)await ifcCheckpoint(control,"texture-pixels",i,count);const pixel=pixels[i];if(pixel?.kind!=="binary"||!/^0[0-9a-fA-F]{8}$/.test(pixel.value))throw new IfcStepError("texture.pixel","Every RGBA pixel must be a byte-aligned 32-bit IFC binary value");for(let channel=0;channel<4;channel++)rgba[i*4+channel]=Number.parseInt(pixel.value.slice(1+channel*2,3+channel*2),16);}
  await ifcCheckpoint(control,"texture-pixels",count,count);return{artifact:{textureId,width,height,components:4,rgba,repeatS,repeatT,transformId},fidelity:"partial",diagnostics:[{code:"texture.mapping-unresolved",severity:"warning",message:"Raw pixel payload only; UV mapping, texture transform and renderer interpretation remain unresolved",entityIds:[textureId]}]};
 }catch(error){scope.rethrowCallerFailure();if(error instanceof IfcStepError&&error.code==="io.cancelled")throw error;return{fidelity:"unsupported",diagnostics:[{code:"texture.pixel-unsupported",severity:"error",message:String(error),entityIds:[textureId]}]};}
}
