export async function planIdentifierForks(text:string,events:readonly ForkPlan[],control:IfcIoControl):Promise<readonly {start:number;end:number;text:string}[]>{
 if(events.length===0)return [];
 if(events.length>64)throw Error("ifc.fork.capacity");
 const captured=events.map(event=>({...event}));
 const sets=new Map<bigint,ForkPlan>(),properties=new Map<bigint,ForkPlan[]>(),newIds=new Set<bigint>();
 for(const event of captured){if(![event.product,event.relation,event.set,event.property,event.newProperty].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)||typeof event.before!=="string"||typeof event.after!=="string"||event.before.length>32767||event.after.length>32767||!event.before.isWellFormed()||!event.after.isWellFormed())throw Error("ifc.fork.source");if(new TextEncoder().encode(writeIfcStepValue({kind:"string",value:event.after}).slice(1,-1)).byteLength>32767)throw Error("ifc.fork.exchange-length");if(sets.has(event.set)||newIds.has(event.newProperty)||event.newProperty<=0n)throw Error("ifc.fork.identity");sets.set(event.set,event);newIds.add(event.newProperty);const group=properties.get(event.property)??[];group.push(event);properties.set(event.property,group)}
 for(const id of sets.keys())if(properties.has(id)||newIds.has(id))throw Error("ifc.fork.identity");
 for(const id of properties.keys())if(newIds.has(id))throw Error("ifc.fork.identity");
 const c=captureIfcIoControl(control),reader=new IfcStepReader(await prepareIfcStepSource(text,c),c),selected=new Map<bigint,{start:number;end:number}>(),clones=new Map<bigint,string>(),seenProperties=new Set<bigint>();
 await reader.take("ISO-10303-21");await reader.take(";");await reader.take("HEADER");await reader.take(";");
 for(const expected of ["FILE_DESCRIPTION","FILE_NAME","FILE_SCHEMA"]){if(await reader.word()!==expected)throw Error("ifc.fork.source");await statementEnd(reader)}
 await reader.take("ENDSEC");await reader.take(";");await reader.take("DATA");await reader.take(";");let count=0;
 while(!await reader.is("ENDSEC")){
  if(++count%reader.batch===0)await ifcCheckpoint(c,"fork-source-scan",reader.origin(),text.length);
  const id=await reader.id(),idEnd=reader.origin();if(newIds.has(id))throw Error("ifc.fork.identity");await reader.take("=");
  const setEvent=sets.get(id),group=properties.get(id);
  if(!setEvent&&!group){await statementEnd(reader);continue}
  if(await reader.is("("))throw Error("ifc.fork.source");
  if(await reader.word()!==(setEvent?"IFCPROPERTYSET":"IFCPROPERTYSINGLEVALUE"))throw Error("ifc.fork.source");
  await reader.take("(");let slot=0,nominalStart=-1,nominalEnd=-1;
  if(!await reader.is(")"))for(;;){await reader.skip();const from=reader.origin(),value=await reader.value(0),to=reader.origin();
   if(setEvent&&slot===4){if(selected.has(id)||value.kind!=="aggregate"||value.value.length!==1||value.value[0]?.kind!=="reference"||value.value[0].value!==setEvent.property)throw Error("ifc.fork.source");selected.set(id,{start:from,end:to})}
   if(group&&slot===2){if(nominalStart!==-1||value.kind!=="typedValue"||value.value.name!=="IFCIDENTIFIER"||value.value.items.length!==1||value.value.items[0]?.kind!=="string"||group.some(event=>event.before!==(value.value.items[0] as {kind:"string";value:string}).value))throw Error("ifc.fork.source");nominalStart=from;nominalEnd=to}
   slot++;if(await reader.is(")"))break;await reader.take(",")
  }
  await reader.take(")");await reader.take(";");const end=reader.origin();
  if(setEvent){if(slot!==5)throw Error("ifc.fork.source")}
  else if(group){if(seenProperties.has(id)||slot!==4||nominalStart<0)throw Error("ifc.fork.source");seenProperties.add(id);for(const event of group){const typed=writeIfcStepValue({kind:"typedValue",value:{name:"IFCIDENTIFIER",items:[{kind:"string",value:event.after}]}});clones.set(event.newProperty,"#"+event.newProperty+text.slice(idEnd,nominalStart)+typed+text.slice(nominalEnd,end))}}
 }
 if(selected.size!==captured.length||clones.size!==captured.length)throw Error("ifc.fork.source");
 const at=reader.origin(),last=text.lastIndexOf("\n",at-1),newline=last>0&&text[last-1]==="\r"?"\r\n":"\n";let previous=at-1;while(previous>=0&&(text[previous]===" "||text[previous]==="\t"))previous--;const prefix=previous<0||text[previous]==="\n"||text[previous]==="\r"?"":newline;
 return [...captured.map(event=>({...selected.get(event.set)!,text:"(#"+event.newProperty+")"})),{start:at,end:at,text:prefix+captured.map(event=>clones.get(event.newProperty)!).join(newline)+newline}]
}
export async function planIdentifierFork(text:string,event:ForkPlan,control:IfcIoControl){return await planIdentifierForks(text,[event],control)}
