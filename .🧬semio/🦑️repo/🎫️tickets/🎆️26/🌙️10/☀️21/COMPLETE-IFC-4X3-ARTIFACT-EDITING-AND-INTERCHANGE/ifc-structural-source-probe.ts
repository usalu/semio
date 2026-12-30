/** 🧷 Research-only same-source lexical seam witness; this grants no preview authority. */
import {resolve} from 'node:path';import {root} from './ifc-straight-sectioned-solid-fixture.ts';import {exactDecimalOrientation} from './ifc-structural-decimal-predicate.ts';
const {parseIfc4x3Step}=await import(resolve(root,'🚪️io/step.ts')),{IfcStepReader}=await import(resolve(root,'🚪️io/step-reader.ts')),{prepareIfcStepSource}=await import(resolve(root,'🚪️io/step-source.ts')),{ifcCheckpoint}=await import(resolve(root,'🚪️io/control.ts'));
type Control={signal?:AbortSignal;batchSize?:number;progress?:(p:{phase:string;completed:number;total:number})=>void};
export async function inspectExactSeamFromSource(source:string,control:Control={}){
 if(typeof source!=='string'||source.length>2_000_000)throw Error('source.limit');
 const snapshot=await parseIfc4x3Step(source,control),item=snapshot.entities.find((e:any)=>e.id===84n),points=snapshot.entities.find((e:any)=>e.id===85n);
 if(item?.name!=='IFCTRIANGULATEDFACESET'||item.args[0]?.kind!=='reference'||item.args[0].value!==85n||points?.name!=='IFCCARTESIANPOINTLIST3D'||points.args[0]?.kind!=='aggregate')throw Error('source.target');
 const graphRows=points.args[0].value,reader=new IfcStepReader(await prepareIfcStepSource(source,control),control);
 await reader.take('ISO-10303-21');await reader.take(';');await reader.take('HEADER');await reader.take(';');for(const name of ['FILE_DESCRIPTION','FILE_NAME','FILE_SCHEMA']){if(await reader.word()!==name)throw Error('source.header');await reader.value(0);await reader.take(';');}await reader.take('ENDSEC');await reader.take(';');await reader.take('DATA');await reader.take(';');
 let found=false;const wanted=new Set([118,121,122]),raw=new Map<number,string[]>(),bits=new Map<number,string[]>();
 while(!await reader.is('ENDSEC')){await ifcCheckpoint(control,'exact-point-scan',reader.origin(),source.length);const start=reader.at,entity=await reader.entity();if(entity.id!==85n)continue;reader.at=start;await reader.id();await reader.take('=');if(await reader.word()!=='IFCCARTESIANPOINTLIST3D')throw Error('source.type');await reader.take('(');await reader.take('(');let row=0;
  if(!await reader.is(')'))for(;;){if(row>=graphRows.length||graphRows[row]?.kind!=='aggregate'||graphRows[row].value.length!==3)throw Error('source.shape');await reader.take('(');const tokens:string[]=[],representations:string[]=[];for(let axis=0;axis<3;axis++){if(axis)await reader.take(',');await reader.skip();const from=reader.at,value=await reader.value(0),to=reader.at,graphValue=graphRows[row].value[axis];if(value.kind!=='real'||graphValue?.kind!=='real'||value.value.bits!==graphValue.value.bits)throw Error('source.bits');tokens.push(reader.text.slice(from,to));representations.push(value.value.bits.toString());}await reader.take(')');if(wanted.has(row)){raw.set(row,tokens);bits.set(row,representations)}row++;if(await reader.is(')'))break;await reader.take(',');}
  if(row!==graphRows.length)throw Error('source.count');await reader.take(')');await reader.take(',');await reader.value(0);await reader.take(')');await reader.take(';');found=true;break;
 }
 if(!found||raw.size!==3)throw Error('source.missing');const order=[121,118,122],plane=order.map(i=>[raw.get(i)![0]!,raw.get(i)![2]!]);return {collinear:exactDecimalOrientation(plane)===0n,bits:order.map(i=>bits.get(i)!)};
}
