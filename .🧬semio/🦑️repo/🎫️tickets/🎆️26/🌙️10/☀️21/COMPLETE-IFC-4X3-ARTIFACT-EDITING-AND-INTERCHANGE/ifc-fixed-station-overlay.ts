/** \u{1f9f0} Composes the fixed sweep station authority with retained source history. */
import {readFileSync} from "node:fs";import {createHash} from "node:crypto";import {join} from "node:path";import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor: "+a);return s.replace(a,()=>b);};
export function fixedStationUpdates(){
 const g=join(root,"\u{1f6aa}\uFE0Fio/geometry/sectioned-solid.ts"),owner=join(root,"\u{1f9ea}\uFE0Fprototype/section-station-edit.ts"),source=join(root,"\u{1f9ea}\uFE0Fprototype/source-edits.ts");
 const hashes:[[string,string],[string,string],[string,string],[string,string],[string,string]]=[[g,"e58f180e46fe43e6e73893b808d6a0d1e685c52ddde5fb572226f3a9eff807df"],[join(root,"🚪️io/geometry/gradient-path.ts"),"64578dc52eb922da619f072f6f780b8594620407c1f04313dc27ca60e498016d"],[join(root,"🚪️io/geometry.ts"),"f1c3c801cb094db3037dc0fcb2933dd036716cb7a8f43fd81002f500441198af"],[owner,"c40a7f72fd015c79a1f5039c544f158f312886c3b846c31714f83d6778933d95"],[source,"02699a2c8fe76b74fe9eeab155d63a47ea52afda7d0f235e74890a7faa27cdde"]];
 for(const [path,hash] of hashes)if(createHash("sha256").update(readFileSync(path)).digest("hex")!==hash)throw Error("fixed station preimage changed: "+path);
 const updates=new Map<string,string>();
 let s=readFileSync(owner,"utf8");
 s=once(s,'import {ifcGradientSectionRangeSteps} from "../\u{1f6aa}\uFE0Fio/geometry/sectioned-solid.ts";','import {ifcGradientSectionRangeSteps,ifcFixedReferenceSteps} from "../\u{1f6aa}\uFE0Fio/geometry/sectioned-solid.ts";\nimport {gradientPathSteps} from "../\u{1f6aa}\uFE0Fio/geometry/gradient-path.ts";');
 s=once(s,'  const item=direct(only(field(representation,"ITEMS")),"IFCSECTIONEDSOLIDHORIZONTAL");','  const item=direct(only(field(representation,"ITEMS")),"IFCSECTIONEDSOLIDHORIZONTAL")??direct(only(field(representation,"ITEMS")),"IFCFIXEDREFERENCESWEPTAREASOLID");');
 s=once(s,'  if(name?.kind!=="string"||name.value.toUpperCase()!=="BODY")return;','  if(name?.kind!=="string"||name.value.toUpperCase()!=="BODY")return;\n  if(item.name==="IFCFIXEDREFERENCESWEPTAREASOLID")return inspectFixedReferenceStation(snapshot,product,definition,representation,item,entries,control);');
 const from=s.indexOf('  const modified=proof.stations.flatMap((station,i)=>{'),to=s.indexOf('  return {entities:{modified}};',from);if(from<0||to<0)throw Error('station diff anchor');
 s=s.slice(0,from)+'  const grouped=new Map<bigint,{index:number;value:IfcValue}[]>();\n  for(const [i,station] of proof.stations.entries()){\n    const number=values[i]!;if(number===station.value)continue;\n    const modified=grouped.get(station.id)??[];\n    modified.push({index:station.index,value:{kind:"typedValue",value:{name:"IFCLENGTHMEASURE",items:[ifcReal(number)]}}});grouped.set(station.id,modified);\n  }\n  return {entities:{modified:[...grouped].map(([id,modified])=>({id,diff:{args:{modified}}}))}};'+s.slice(to+'  return {entities:{modified}};'.length);
 s+='\n'+readFileSync(join(import.meta.dirname,"ifc-fixed-station-owner-candidate.ts"),"utf8");updates.set(owner,s);
 let t=readFileSync(source,"utf8");
 t=once(t,'captureEqual = false, sectionStation = false): Promise<boolean>','captureEqual = false, sectionStation: "point"|"fixed"|undefined = undefined): Promise<boolean>');
 t=once(t,'index === (sectionStation?5:4)','index === (sectionStation==="point"?5:sectionStation==="fixed"?6:4)');
 const x=t.indexOf('        const sectionStation=expected?.has(0)'),y=t.indexOf('        if (!await inspectArguments',x);if(x<0||y<0)throw Error('source inspection anchor');
 t=t.slice(0,x)+'        const sectionStation=expected?.has(0)===true&&name==="IFCPOINTBYDISTANCEEXPRESSION"?"point":name==="IFCFIXEDREFERENCESWEPTAREASOLID"&&expected&&[...expected.keys()].every(index=>index===3||index===4)?"fixed":undefined;\n        if(expected&&(!sectionStation&&(expected.size!==1||name!=="IFCPROPERTYSINGLEVALUE"||!expected.has(2))||sectionStation==="point"&&expected.size!==1||sectionStation==="fixed"&&(expected.size!==slots.size||[...slots.keys()].some(index=>!expected.has(index)))))return;\n'+t.slice(y);
 const a=t.indexOf('      if(slots.size!==1)return;'),b=t.indexOf('\n    }',a);if(a<0||b<0)throw Error('typed slots anchor');
 t=t.slice(0,a)+'      if(slots.size===1&&slots.has(2))continue;\n      const valid=slots.size===1&&slots.has(0)||slots.size>=1&&slots.size<=2&&[...slots].every(index=>index===3||index===4);\n      if(!valid||[...slots].some(index=>{const value=plan.entities.get(id)?.get(index);return !value||!sectionStationMeasure(value);}))return;'+t.slice(b);
 t=once(t,'if (!inverse||entry.index===0&&!sectionStationMeasure(inverse))','if (!inverse||entry.index!==2&&!sectionStationMeasure(inverse))');
 updates.set(source,t);return updates;
}
