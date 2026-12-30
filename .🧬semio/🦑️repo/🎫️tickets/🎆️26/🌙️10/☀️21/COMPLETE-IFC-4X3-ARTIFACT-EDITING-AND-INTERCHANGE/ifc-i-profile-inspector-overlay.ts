/** 🧱 Add bounded I-profile dimensions to the existing read-only material tree. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),inspector=resolve(root,"material-inspector.ts"),panel=resolve(root,"material-panel.ts");
const one=(source:string,anchor:string,replacement:string)=>{if(source.split(anchor).length!==2)throw Error("I profile inspector anchor "+anchor);return source.replace(anchor,()=>replacement)};
export function iProfileInspectorSource(source:string){
 source=one(source,'import { ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";','import { ifc4x3Catalog, ifcAttributeDeclarations, ifcIsSubtype } from "../🧬️schema/📚️catalog/🟦️.ts";');
 const helpers=`/** 📐 Prove the original project SI length unit for a profile label. */
async function iProfileLengthUnit(records:ReadonlyMap<bigint,IfcEntity>,project:IfcEntity|undefined,control:IfcIoControl):Promise<string>{
 if(!project||project.name!=="IFCPROJECT"||project.complex?.length)return "unresolved";
 const assignmentValue=declaredField(project,"UNITSINCONTEXT").value,assignment=assignmentValue?.kind==="reference"?records.get(assignmentValue.value):undefined;
 if(assignment?.name!=="IFCUNITASSIGNMENT"||assignment.complex?.length)return "unresolved";
 const members=declaredField(assignment,"UNITS").value;if(members?.kind!=="aggregate"||members.value.length<1||members.value.length>4096)return "unresolved";
 const seen=new Set<bigint>();let length:IfcEntity|undefined;
 for(const [index,value] of members.value.entries()){
  if(index&&index%256===0)await ifcCheckpoint(control,"i-profile-units",index,members.value.length);
  if(value.kind!=="reference"||seen.has(value.value))return "unresolved";seen.add(value.value);
  const unit=records.get(value.value);if(!unit||unit.complex?.length)return "unresolved";
  if(!ifcIsSubtype(unit.name,"IFCNAMEDUNIT")){if(unit.name!=="IFCDERIVEDUNIT"&&unit.name!=="IFCMONETARYUNIT")return "unresolved";continue;}
  const type=declaredField(unit,"UNITTYPE").value;if(type?.kind!=="enum"||!ifc4x3Catalog.types.IFCUNITENUM.members.includes(type.value))return "unresolved";
  if(type.value==="LENGTHUNIT"){if(length)return "unresolved";length=unit}
 }
 control.signal?.throwIfAborted();if(length?.name!=="IFCSIUNIT")return "unresolved";
 const dimension=length.args[0],name=declaredField(length,"NAME").value,prefix=declaredField(length,"PREFIX").value;
 if(dimension?.kind!=="derived"||name?.kind!=="enum"||name.value!=="METRE"||!prefix)return "unresolved";
 const prefixes:Record<string,string>={EXA:"Em",PETA:"Pm",TERA:"Tm",GIGA:"Gm",MEGA:"Mm",KILO:"km",HECTO:"hm",DECA:"dam",DECI:"dm",CENTI:"cm",MILLI:"mm",MICRO:"µm",NANO:"nm",PICO:"pm",FEMTO:"fm",ATTO:"am"};
 return prefix.kind==="unset"?"m":prefix.kind==="enum"?prefixes[prefix.value]??"unresolved":"unresolved";
}
/** 📏 Admit only the renderer-supported finite I-section shape fields. */
function iProfileDimensions(entity:IfcEntity):{name:string;value:string}[]|undefined{
 const declarations=ifcAttributeDeclarations(entity.name);if(entity.name!=="IFCISHAPEPROFILEDEF"||entity.complex?.length||!declarations||declarations.length!==entity.args.length)return;
 const names=["OVERALLWIDTH","OVERALLDEPTH","WEBTHICKNESS","FLANGETHICKNESS","FILLETRADIUS"] as const,domains=["IFCPOSITIVELENGTHMEASURE","IFCPOSITIVELENGTHMEASURE","IFCPOSITIVELENGTHMEASURE","IFCPOSITIVELENGTHMEASURE","IFCNONNEGATIVELENGTHMEASURE"];
 const type=declaredField(entity,"PROFILETYPE").value,edge=declaredField(entity,"FLANGEEDGERADIUS").value,slope=declaredField(entity,"FLANGESLOPE").value;if(type?.kind!=="enum"||type.value!=="AREA"||edge?.kind!=="unset"||slope?.kind!=="unset")return;
 const values:(number|undefined)[]=[];for(const [i,name] of names.entries()){const field=declaredField(entity,name),value=field.value;if(field.index<0||field.domain?.kind!=="named"||field.domain.name!==domains[i]||!value)return;if(i===4&&value.kind==="unset"){values.push(undefined);continue}if(value.kind!=="real"&&value.kind!=="integer")return;const n=value.kind==="real"?ifcNumber(value):Number(value.value);if(!Number.isFinite(n)||(i===4?n<0:n<=0))return;values.push(n)}
 const [width,depth,web,flange,fillet]=values as [number,number,number,number,number|undefined],radius=fillet??0;if(web>=width||2*flange>=depth||radius>0&&(radius>=(width-web)/2||radius>=(depth-2*flange)/2))return;
 return names.flatMap((name,i)=>values[i]===undefined?[]:[{name,value:String(values[i])}]);
}

`;
 source=one(source,'/** 🧱 Inspect source-identified material associations',helpers+'/** 🧱 Inspect source-identified material associations');
 source=one(source,'  const units = await ifcProjectUnitLabels(records, projects === 1 ? project : undefined, control);','  const units = await ifcProjectUnitLabels(records, projects === 1 ? project : undefined, control);\n  let iProfileUnit:Promise<string>|undefined;');
 const anchor='    for (const name of scalarFields[entity.name] ?? []) {';
 source=one(source,anchor,'    if(entity.name==="IFCISHAPEPROFILEDEF"){const dimensions=iProfileDimensions(entity);if(!dimensions)issue(`#${id}: invalid or unsupported I profile dimensions`);else{const unit=await (iProfileUnit??=iProfileLengthUnit(records,projects===1?project:undefined,control));for(const field of dimensions)result.attributes.push({...field,unit})}}\n'+anchor);
 return source;
}
export function iProfilePanelSource(source:string){
 source=one(source,'attributes: { LAYERTHICKNESS: "Layer thickness",','attributes: { OVERALLWIDTH: "Overall width", OVERALLDEPTH: "Overall depth", WEBTHICKNESS: "Web thickness", FLANGETHICKNESS: "Flange thickness", FILLETRADIUS: "Fillet radius", LAYERTHICKNESS: "Layer thickness",');
 source=one(source,'attributes: { LAYERTHICKNESS: "Schichtdicke",','attributes: { OVERALLWIDTH: "Gesamtbreite", OVERALLDEPTH: "Gesamthöhe", WEBTHICKNESS: "Stegdicke", FLANGETHICKNESS: "Flanschdicke", FILLETRADIUS: "Ausrundungsradius", LAYERTHICKNESS: "Schichtdicke",');
 source=one(source,'    unset: "No material assigned",','    invalidIProfile: "Invalid or unsupported I-section dimensions", unset: "No material assigned",');
 source=one(source,'    unset: "Kein Material zugeordnet",','    invalidIProfile: "Ungültige oder nicht unterstützte I-Profil-Abmessungen", unset: "Kein Material zugeordnet",');
 return one(source,'diagnostics.slice(0, 8).join(" · ")','diagnostics.slice(0, 8).map(message=>message.replace(/^(#\\d+): invalid or unsupported I profile dimensions$/,(_,id:string)=>id+": "+text.invalidIProfile)).join(" · ")');
}
export function iProfileInspectorUpdates(){return new Map([[inspector,iProfileInspectorSource(readFileSync(inspector,"utf8"))],[panel,iProfilePanelSource(readFileSync(panel,"utf8"))]])}
export function register(){for(const [path,contents] of iProfileInspectorUpdates())plugin({name:"i-profile-"+path,setup(builder){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");builder.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}})}
