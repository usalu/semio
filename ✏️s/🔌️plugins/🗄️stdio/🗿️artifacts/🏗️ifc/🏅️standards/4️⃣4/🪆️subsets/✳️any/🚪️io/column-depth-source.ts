import {IfcStepReader} from "../../../../🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../../../../🔖️4x3/🪆️subsets/✳️any/🚪️io/step-source.ts";
import {captureIfcIoControlScope,ifcCheckpoint} from "../../../../🔖️4x3/🪆️subsets/✳️any/🚪️io/control.ts";
type Control={signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void};
const fail=():never=>{throw Error("ifc.depth.source")};
export async function depthSpan(source:string,solid:bigint,control:Control){
 const scope=captureIfcIoControlScope({signal:control.signal,progress:(e:any)=>control.progress(e.phase,e.completed,e.total)}),opts={...scope.control,maxDepth:64,maxNumericCodeUnits:4096,maxValues:4000000};
 return scope.run(async()=>{const r=new IfcStepReader(await prepareIfcStepSource(source,opts),opts);if(r.text.charCodeAt(0)===0xfeff)r.at=1;await r.take("ISO-10303-21");await r.take(";");await r.take("HEADER");await r.take(";");for(const name of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await r.word()!==name)fail();await r.value(0);await r.take(";")}await r.take("ENDSEC");await r.take(";");await r.take("DATA");await r.take(";");let result:{start:number;end:number;raw:string}|undefined,count=0;
 while(!await r.is("ENDSEC")){if(++count%256===0)await ifcCheckpoint(opts,"depth-source",r.origin(),source.length);const id=await r.id();await r.take("=");if(await r.is("(")){if(id===solid)fail();await r.take("(");while(!await r.is(")")){await r.word();await r.args()}await r.take(")");await r.take(";");continue}const type=await r.word();if(id!==solid){await r.value(0);await r.take(";");continue}if(result||type!=="IFCEXTRUDEDAREASOLID")fail();await r.take("(");for(let i=0;i<4;i++){if(i)await r.take(",");await r.skip();const from=r.at,start=r.origin(),value=await r.value(0),to=r.at,end=r.source.offset(to-1)+1;if(i===3){const raw=r.text.slice(from,to);if(value.kind!=="real"||raw.length>4096||source.slice(start,end)!==raw)fail();result={start,end,raw}}}await r.take(")");await r.take(";")}
 await r.take("ENDSEC");await r.take(";");await r.take("END-ISO-10303-21");await r.take(";");await r.skip();if(r.at!==r.text.length||!result)fail();return result!});
}

