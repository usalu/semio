/** 🧰 Reads the bounded authored STEP graph and both certificate literal views once. */
import {IFC_SOLID_SOURCE_MAX_ENTITIES,IFC_SOLID_SOURCE_MAX_VALUES} from "../solid-source-limits.ts";
import {ifcCheckpoint,parseIfcSolidCoordinates,type IfcIoControl} from "../step.ts";
import type {IfcEntity} from "../../🧬️schema/📸️snapshot/🟦️.ts";

type Point=[bigint,bigint,bigint];
type Input={
 entities:ReadonlyMap<bigint,IfcEntity>;
 real:ReadonlyMap<bigint,Point>;
 numeric:ReadonlyMap<bigint,Point>;
};

export class IfcExactSolidInputError extends Error {
 constructor(readonly field:"header"|"rank"){super("ifc.brep.exact-input."+field);}
}

/** 🧭 Retains the private parser result for the original source and request only. */
export class IfcExactSolidInput {
 #pending:Promise<Input>|undefined;
 #topology:ReturnType<typeof parseIfcSolidCoordinates>|undefined;
 readonly #source:string;
 readonly #request:IfcIoControl;
 constructor(source:string,request:IfcIoControl){
  this.#source=source;
  this.#request=request;
 }

 /** 🗺️ Exposes the same bounded IFC graph to trusted source ownership checks. */
 static async topology(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  return (await this.#capture(owner,source,request)).snapshot;
 }
 static read(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  const topology=this.#capture(owner,source,request);
  return owner.#pending??=readInput(request,topology);
 }
 static #capture(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  request.signal?.throwIfAborted();
  if(owner.#source!==source||owner.#request!==request)throw Error("ifc.brep.exact-input.owner");
  return owner.#topology??=parseIfcSolidCoordinates(source,ifcSolidInputControl(request));
 }
}

export function ifcSolidInputControl(request:IfcIoControl){
 return {...request,maxEntities:Math.min(IFC_SOLID_SOURCE_MAX_ENTITIES,request.maxEntities??IFC_SOLID_SOURCE_MAX_ENTITIES),maxValues:Math.min(IFC_SOLID_SOURCE_MAX_VALUES,request.maxValues??IFC_SOLID_SOURCE_MAX_VALUES),batchSize:128};
}

function decimal(token:string){
 const parts=/^([+-]?)([0-9]{1,32})(?:\.([0-9]{0,64}))?(?:[Ee]([+-]?[0-9]{1,3}))?$/u.exec(token);
 if(!parts)return;
 const fraction=parts[3]??"",shift=16+Number(parts[4]??0)-fraction.length;
 if(Math.abs(shift)>64)return;
 const signed=(parts[1]==="-"?-1n:1n)*BigInt(parts[2]!+fraction),factor=10n**BigInt(Math.abs(shift));
 const value=shift>=0?signed*factor:signed%factor===0n?signed/factor:undefined;
 if(value!==undefined)return {value,hasPoint:parts[3]!==undefined};
}

async function readInput(request:IfcIoControl,topology:ReturnType<typeof parseIfcSolidCoordinates>):Promise<Input>{
 const {snapshot,coordinates}=await topology;
 const control=ifcSolidInputControl(request);
 const real=new Map<bigint,Point>(),numeric=new Map<bigint,Point>(),entities=new Map<bigint,IfcEntity>();
 for(const [index,entity] of snapshot.entities.entries()){
  if(index%128===0)await ifcCheckpoint(control,"solid-coordinates",index,snapshot.entities.length);
  const {id,name,args}=entity;
  entities.set(id,entity);
  if(entity.complex?.length||name!=="IFCCARTESIANPOINT"&&name!=="IFCDIRECTION")continue;
  const values=args[0];
  if(values?.kind!=="aggregate"||args.length!==1)throw new IfcExactSolidInputError("rank");
  if(values.value.length>3)throw new IfcExactSolidInputError("rank");
  const tokens=coordinates.get(id)?.[0];
  if(tokens?.length!==3)continue;
  const [a,b,c]=tokens.map(decimal);
  if(!a||!b||!c)continue;
  const point:Point=[a.value,b.value,c.value];
  numeric.set(id,point);
  if(a.hasPoint&&b.hasPoint&&c.hasPoint)real.set(id,point);
 }
 await ifcCheckpoint(control,"solid-coordinates",snapshot.entities.length,snapshot.entities.length);
 return {entities,real,numeric};
}
