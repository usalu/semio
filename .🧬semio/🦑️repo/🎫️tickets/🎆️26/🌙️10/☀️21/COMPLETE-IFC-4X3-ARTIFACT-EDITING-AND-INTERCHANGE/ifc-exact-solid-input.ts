/** 🧰 Reads the bounded authored STEP graph and both certificate literal views once. */
import {IfcStepReader} from "../step-reader.ts";
import {prepareIfcStepSource} from "../step-source.ts";
import {parseIfc4x3Step,type IfcIoControl} from "../step.ts";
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
 readonly #source:string;
 readonly #request:IfcIoControl;
 constructor(source:string,request:IfcIoControl){
  this.#source=source;
  this.#request=request;
 }

 static read(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  request.signal?.throwIfAborted();
  if(owner.#source!==source||owner.#request!==request)throw Error("ifc.brep.exact-input.owner");
  return owner.#pending??=readInput(source,request);
 }
}

export function ifcSolidInputControl(request:IfcIoControl){
 return {...request,maxEntities:Math.min(4096,request.maxEntities??4096),maxValues:Math.min(65536,request.maxValues??65536),batchSize:128};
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

async function readInput(source:string,request:IfcIoControl):Promise<Input>{
 const control=ifcSolidInputControl(request);
 const snapshot=await parseIfc4x3Step(source,control);
 const reader=new IfcStepReader(await prepareIfcStepSource(source,control),control);
 const real=new Map<bigint,Point>(),numeric=new Map<bigint,Point>();
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const label of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){
  if(await reader.word()!==label)throw new IfcExactSolidInputError("header");
  await reader.args();await reader.take(";");
 }
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");
 while(!await reader.is("ENDSEC")){
  const id=await reader.id();await reader.take("=");
  if(await reader.is("(")){await reader.skipStatementTail("solid-coordinates");continue;}
  const name=await reader.word();
  if(name!=="IFCCARTESIANPOINT"&&name!=="IFCDIRECTION"){await reader.skipStatementTail("solid-coordinates");continue;}
  await reader.take("(");await reader.take("(");
  const values:bigint[]=[];
  let rank=0,allReal=true;
  for(;;){
   if(rank++===3)throw new IfcExactSolidInputError("rank");
   await reader.skip();const from=reader.at;
   await reader.value(2);
   const part=decimal(reader.text.slice(from,reader.at));
   if(part)values.push(part.value);
   if(!part?.hasPoint)allReal=false;
   if(!await reader.is(","))break;
   await reader.take(",");
  }
  await reader.take(")");await reader.take(")");await reader.take(";");
  if(values.length===3){
   const point=values as Point;
   numeric.set(id,point);
   if(allReal)real.set(id,point);
  }
 }
 return {entities:new Map(snapshot.entities.map(row=>[row.id,row])),real,numeric};
}
