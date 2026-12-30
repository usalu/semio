import {IfcStepReader} from "../🚪️io/step-reader.ts";
import {prepareIfcStepSource} from "../🚪️io/step-source.ts";
import {captureIfcIoControl,ifcCheckpoint,type IfcIoControl} from "../🚪️io/control.ts";
import {writeIfcStepValue} from "../🚪️io/step-values.ts";
async function statementEnd(reader:InstanceType<typeof IfcStepReader>){while(reader.at<reader.text.length){const char=reader.text[reader.at];if(char===";"){reader.at++;return}if(char==="'")await reader.string();else if(char==='"')await reader.value(0);else if(reader.text.startsWith("/*",reader.at))await reader.skip();else reader.at++;if(reader.at%4096===0)await reader.checkpoint("fork-source-scan")}throw Error("ifc.fork.source")};
export type ForkPlan={product:bigint;relation:bigint;set:bigint;property:bigint;newProperty:bigint;before:string;after:string;membersBefore:readonly bigint[]};
export async function planIdentifierForks(text:string,input:readonly ForkPlan[],control:IfcIoControl):Promise<readonly {start:number;end:number;text:string}[]>{
 if(input.length===0)return [];
 if(input.length>64)throw Error("ifc.fork.capacity");
 const events=input.map(event=>({...event,membersBefore:[...event.membersBefore]}));
 type Group={events:ForkPlan[];baseline:bigint[];current:bigint[]};
 const sets=new Map<bigint,Group>(),properties=new Map<bigint,ForkPlan[]>(),newIds=new Set<bigint>();
 for(const event of events){
  if(![event.product,event.relation,event.set,event.property,event.newProperty].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||typeof event.before!=="string"||typeof event.after!=="string"||event.before.length>32767||event.after.length>32767||!event.before.isWellFormed()||!event.after.isWellFormed())throw Error("ifc.fork.source");
  if(new TextEncoder().encode(writeIfcStepValue({kind:"string",value:event.after}).slice(1,-1)).byteLength>32767)throw Error("ifc.fork.exchange-length");
  if(newIds.has(event.newProperty)||event.membersBefore.length<1||event.membersBefore.length>4096||new Set(event.membersBefore).size!==event.membersBefore.length||!event.membersBefore.every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n))throw Error("ifc.fork.identity");
  let set=sets.get(event.set);if(!set){set={events:[],baseline:[...event.membersBefore],current:[...event.membersBefore]};sets.set(event.set,set)}
  if(set.current.length!==event.membersBefore.length||set.current.some((id,index)=>id!==event.membersBefore[index]))throw Error("ifc.fork.source");
  const index=set.current.indexOf(event.property);if(index<0||set.current.includes(event.newProperty)||!set.baseline.includes(event.property)||set.events.some(existing=>existing.property===event.property))throw Error("ifc.fork.source");
  set.current[index]=event.newProperty;set.events.push(event);newIds.add(event.newProperty);
  const group=properties.get(event.property)??[];group.push(event);properties.set(event.property,group)
 }
 for(const id of sets.keys())if(properties.has(id)||newIds.has(id))throw Error("ifc.fork.identity");
 for(const id of properties.keys())if(newIds.has(id))throw Error("ifc.fork.identity");
 const c=captureIfcIoControl(control),reader=new IfcStepReader(await prepareIfcStepSource(text,c),c),selected=new Map<bigint,{start:number;end:number}>(),clones=new Map<bigint,string>(),seenSets=new Set<bigint>(),seenProperties=new Set<bigint>();
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const expected of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await reader.word()!==expected)throw Error("ifc.fork.source");await statementEnd(reader)}
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");let count=0;
 while(!await reader.is("ENDSEC")){
  if(++count%reader.batch===0)await ifcCheckpoint(c,"fork-source-scan",reader.origin(),text.length);
  const id=await reader.id(),idEnd=reader.origin();if(newIds.has(id))throw Error("ifc.fork.identity");await reader.take("=");
  const set=sets.get(id),group=properties.get(id);
  if(!set&&!group){await statementEnd(reader);continue}
  if(await reader.is("("))throw Error("ifc.fork.source");
  if(await reader.word()!==(set?"IFCPROPERTYSET":"IFCPROPERTYSINGLEVALUE"))throw Error("ifc.fork.source");
  await reader.take("(");let slot=0,nominalStart=-1,nominalEnd=-1;
  if(!await reader.is(")"))for(;;){
   if(set&&slot===4){
    if(seenSets.has(id))throw Error("ifc.fork.source");seenSets.add(id);await reader.take("(");const members:bigint[]=[],spans:{start:number;end:number}[]=[];
    if(!await reader.is(")"))for(;;){if(members.length>=4096)throw Error("ifc.fork.members");await reader.skip();const from=reader.origin(),member=await reader.id(),to=reader.origin();members.push(member);spans.push({start:from,end:to});if(await reader.is(")"))break;await reader.take(",")}
    await reader.take(")");
    if(members.length!==set.baseline.length||members.some((member,index)=>member!==set.baseline[index]))throw Error("ifc.fork.source");
    for(const event of set.events){const index=set.baseline.indexOf(event.property);if(index<0||selected.has(event.newProperty))throw Error("ifc.fork.source");selected.set(event.newProperty,spans[index]!)}
   }else{
    await reader.skip();const from=reader.origin(),value=await reader.value(0),to=reader.origin();
    if(group&&slot===2){if(nominalStart!==-1||value.kind!=="typedValue"||value.value.name!=="IFCIDENTIFIER"||value.value.items.length!==1||value.value.items[0]?.kind!=="string"||group.some(event=>event.before!==(value.value.items[0] as {kind:"string";value:string}).value))throw Error("ifc.fork.source");nominalStart=from;nominalEnd=to}
   }
   slot++;if(await reader.is(")"))break;await reader.take(",")
  }
  await reader.take(")");await reader.take(";");const end=reader.origin();
  if(set){if(slot!==5)throw Error("ifc.fork.source")}
  else if(group){if(seenProperties.has(id)||slot!==4||nominalStart<0)throw Error("ifc.fork.source");seenProperties.add(id);for(const event of group){const typed=writeIfcStepValue({kind:"typedValue",value:{name:"IFCIDENTIFIER",items:[{kind:"string",value:event.after}]}});clones.set(event.newProperty,"#"+event.newProperty+text.slice(idEnd,nominalStart)+typed+text.slice(nominalEnd,end))}}
 }
 if(selected.size!==events.length||clones.size!==events.length)throw Error("ifc.fork.source");
 const at=reader.origin(),last=text.lastIndexOf("\n",at-1),newline=last>0&&text[last-1]==="\r"?"\r\n":"\n";let previous=at-1;while(previous>=0&&(text[previous]===" "||text[previous]==="\t"))previous--;const prefix=previous<0||text[previous]==="\n"||text[previous]==="\r"?"":newline;
 return [...events.map(event=>({...selected.get(event.newProperty)!,text:"#"+event.newProperty})),{start:at,end:at,text:prefix+events.map(event=>clones.get(event.newProperty)!).join(newline)+newline}]
}
export async function planIdentifierFork(text:string,event:ForkPlan,control:IfcIoControl){return await planIdentifierForks(text,[event],control)}
