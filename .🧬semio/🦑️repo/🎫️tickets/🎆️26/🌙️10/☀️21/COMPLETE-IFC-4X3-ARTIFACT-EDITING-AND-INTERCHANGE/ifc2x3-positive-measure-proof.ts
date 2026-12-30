import {parsePositiveDecimal} from "./ifc2x3-positive-decimal.ts";
type Value={kind:"ref";value:bigint}|{kind:"str"|"binary"|"enum";value:string}|{kind:"int";value:bigint}|{kind:"real";value:{negative:boolean;coefficient:string;scale:number;exponent?:number}}|{kind:"list";values:Value[]}|{kind:"typed";typeName:string;values:Value[]}|{kind:"unset"|"derived"};
type Entity={typeName:string;arguments:Value[]};
type Instance={id:bigint;entities:Entity[]};
type Snapshot={document:{instances:Instance[];header:{fileDescription:Value[];fileName:Value[];fileSchema:Value[]}}};
type TypeExpr={kind:string;name?:string;aggregate?:string;lower?:number|null;item?:{kind:string;name?:string}};
type Catalog={ifc2x3AttributeDeclarations(name:string):readonly {name:string;derived:boolean;typeExpr:TypeExpr}[]|undefined;ifc2x3IsSubtype(actual:string,expected:string):boolean;ifc2x3SelectAccepts(select:string,actual:string):boolean;ifc2x3EnumMembers(name:string):readonly string[]|undefined;ifc2x3ResolveType(expr:{kind:"named";name:string;width:null;fixed:false}):{kind:string;name?:string}|undefined};
type Target={product:bigint;relation:bigint;set:bigint;property:bigint};
const ref=(v:Value|undefined)=>v?.kind==="ref"?v.value:undefined;
const enumeration=(v:Value|undefined)=>v?.kind==="enum"?v.value:undefined;
const prefixes:Record<string,number>={EXA:18,PETA:15,TERA:12,GIGA:9,MEGA:6,KILO:3,HECTO:2,DECA:1,DECI:-1,CENTI:-2,MILLI:-3,MICRO:-6,NANO:-9,PICO:-12,FEMTO:-15,ATTO:-18};
/** 🔒 Examine a borrowed IFC2x3 snapshot; this result is not a transferable edit authorization. */
export async function provePositiveLength(snapshot:Snapshot,catalog:Catalog,target:Target,revision:string,current:()=>string,signal:AbortSignal,yieldControl:()=>Promise<void>){
 const document=snapshot.document,source=document.instances,length=source.length;
 if(!revision||length<1||length>1_000_000||Object.values(target).some(x=>typeof x!=="bigint"||x<=0n))throw Error("ifc.measure.request");
 const check=()=>{signal.throwIfAborted();if(current()!==revision||snapshot.document!==document||document.instances!==source||source.length!==length)throw Error("ifc.measure.stale")};const header=document.header,text=(v:Value|undefined)=>v?.kind==="str",strings=(v:Value|undefined)=>v?.kind==="list"&&v.values.length>0&&v.values.every(text);if(!header||header.fileDescription.length!==2||!strings(header.fileDescription[0])||!text(header.fileDescription[1])||header.fileName.length!==7||![0,1,4,5,6].every(i=>text(header.fileName[i]))||!strings(header.fileName[2])||!strings(header.fileName[3])||header.fileSchema.length!==1||header.fileSchema[0]?.kind!=="list"||header.fileSchema[0].values.length!==1||header.fileSchema[0].values[0]?.kind!=="str"||header.fileSchema[0].values[0].value!=="IFC2X3")throw Error("ifc.measure.header");let work=0;
 const tick=():Promise<void>|undefined=>{if(++work>4_000_000)throw Error("ifc.measure.limit");if(work%256===0){check();return yieldControl().then(check)}};
 const instances=new Map<bigint,Instance>(),incoming=new Map<bigint,{count:number;first?:bigint}>([[target.set,{count:0}],[target.property,{count:0}]]),projectIds:bigint[]=[];let projectCount=0;
 check();for(const instance of source){if(instance.id<=0n||instances.has(instance.id)||instance.entities.length<1||instance.entities.length>64)throw Error("ifc.measure.identity");instances.set(instance.id,instance);if(instance.entities.some(x=>x.typeName==="IFCPROJECT")){projectCount++;if(projectCount===1)projectIds.push(instance.id)}
  const stack:{value:Value;depth:number}[]=[];for(const entity of instance.entities){if(entity.arguments.length>65536)throw Error("ifc.measure.limit");for(const value of entity.arguments)stack.push({value,depth:0})}
  while(stack.length){const {value,depth}=stack.pop()!;if(depth>64)throw Error("ifc.measure.limit");if(value.kind==="ref"&&incoming.has(value.value)){const entry=incoming.get(value.value)!;entry.count++;entry.first??=instance.id;}if(value.kind==="list"||value.kind==="typed"){if(value.values.length>65536||depth===64&&value.values.length)throw Error("ifc.measure.limit");for(const child of value.values)stack.push({value:child,depth:depth+1})}{const pending=tick();if(pending)await pending}}
  {const pending=tick();if(pending)await pending};
 }
 const one=(id:bigint,type?:string)=>{const i=instances.get(id);if(!i||i.entities.length!==1||type&&i.entities[0]!.typeName!==type)throw Error("ifc.measure.owner");return i.entities[0]!};
 const field=(entity:Entity,name:string,type:string,aggregate=false,derived=false)=>{const fields=catalog.ifc2x3AttributeDeclarations(entity.typeName);if(!fields||fields.length!==entity.arguments.length)throw Error("ifc.measure.declaration");const found=fields.map((f,i)=>({f,i})).filter(x=>x.f.name===name);if(found.length!==1||found[0]!.f.derived!==derived)throw Error("ifc.measure.declaration");const {f,i}=found[0]!,t=f.typeExpr;if(aggregate?(t.kind!=="aggregate"||t.aggregate!=="SET"||t.lower!==1||t.item?.kind!=="named"||t.item.name!==type):(t.kind!=="named"||t.name!==type))throw Error("ifc.measure.declaration");return entity.arguments[i]};
 const refs=(v:Value|undefined)=>{if(v?.kind!=="list"||!v.values.length||v.values.length>65536)throw Error("ifc.measure.list");const values=v.values.map(ref);if(values.some(x=>x===undefined)||new Set(values).size!==values.length)throw Error("ifc.measure.list");return values as bigint[]};
 const product=one(target.product),relation=one(target.relation,"IFCRELDEFINESBYPROPERTIES"),set=one(target.set,"IFCPROPERTYSET"),property=one(target.property,"IFCPROPERTYSINGLEVALUE");
 if(!catalog.ifc2x3IsSubtype(product.typeName,"IFCOBJECT")||catalog.ifc2x3IsSubtype(product.typeName,"IFCTYPEOBJECT"))throw Error("ifc.measure.occurrence");
 const related=refs(field(relation,"RelatedObjects","IFCOBJECT",true));if(related.length!==1||related[0]!==target.product||ref(field(relation,"RelatingPropertyDefinition","IFCPROPERTYSETDEFINITION"))!==target.set||!refs(field(set,"HasProperties","IFCPROPERTY",true)).includes(target.property))throw Error("ifc.measure.relation");
 if(incoming.get(target.set)!.count!==1||incoming.get(target.set)!.first!==target.relation||incoming.get(target.property)!.count!==1||incoming.get(target.property)!.first!==target.set)throw Error("ifc.measure.shared");
 const nominal=field(property,"NominalValue","IFCVALUE");if(nominal?.kind!=="typed"||nominal.typeName!=="IFCPOSITIVELENGTHMEASURE"||nominal.values.length!==1||nominal.values[0]?.kind!=="real"||!catalog.ifc2x3SelectAccepts("IFCVALUE",nominal.typeName)||catalog.ifc2x3ResolveType({kind:"named",name:nominal.typeName,width:null,fixed:false})?.name!=="REAL")throw Error("ifc.measure.type");
 const d=nominal.values[0].value,power=(d.exponent??0)-d.scale;if(d.negative||!Number.isSafeInteger(power))throw Error("ifc.measure.positive");const decimal=parsePositiveDecimal(d.coefficient+".E"+power).token;
 const unitField=field(property,"Unit","IFCUNIT");
 const validEnum=(name:string,value:Value|undefined)=>{const text=enumeration(value);return text!==undefined&&!!catalog.ifc2x3EnumMembers(name)?.includes(text)};
 const readSI=(id:bigint,via:"project"|"explicit")=>{const u=one(id,"IFCSIUNIT"),dim=field(u,"Dimensions","IFCDIMENSIONALEXPONENTS",false,true),type=field(u,"UnitType","IFCUNITENUM"),name=field(u,"Name","IFCSIUNITNAME"),prefix=field(u,"Prefix","IFCSIPREFIX");if(dim?.kind!=="derived"||enumeration(type)!=="LENGTHUNIT"||enumeration(name)!=="METRE"||!prefix)throw Error("ifc.measure.unit");const scale10=prefix.kind==="unset"?0:prefixes[enumeration(prefix)??""];if(scale10===undefined)throw Error("ifc.measure.unit");return{id,via,scale10}};
 let unit:ReturnType<typeof readSI>;
 if(unitField?.kind==="ref")unit=readSI(unitField.value,"explicit");
 else if(unitField?.kind==="unset"){if(projectCount!==1)throw Error("ifc.measure.project");const project=one(projectIds[0]!,"IFCPROJECT"),aid=ref(field(project,"UnitsInContext","IFCUNITASSIGNMENT"));if(aid===undefined)throw Error("ifc.measure.unit");const assignment=one(aid,"IFCUNITASSIGNMENT"),ids=refs(field(assignment,"Units","IFCUNIT",true)),lengthUnits:bigint[]=[];
  for(const id of ids){const u=one(id);if(catalog.ifc2x3IsSubtype(u.typeName,"IFCNAMEDUNIT")){const type=enumeration(field(u,"UnitType","IFCUNITENUM"));if(!validEnum("IFCUNITENUM",field(u,"UnitType","IFCUNITENUM")))throw Error("ifc.measure.unit");if(type==="LENGTHUNIT")lengthUnits.push(id)}
   else if(u.typeName==="IFCDERIVEDUNIT"){if(!validEnum("IFCDERIVEDUNITENUM",field(u,"UnitType","IFCDERIVEDUNITENUM")))throw Error("ifc.measure.unit")}
   else if(u.typeName==="IFCMONETARYUNIT"){if(!validEnum("IFCCURRENCYENUM",field(u,"Currency","IFCCURRENCYENUM")))throw Error("ifc.measure.unit")}
   else throw Error("ifc.measure.unit");{const pending=tick();if(pending)await pending}}
  if(lengthUnits.length!==1)throw Error("ifc.measure.unit");unit=readSI(lengthUnits[0]!,"project");
 }else throw Error("ifc.measure.unit");
 check();return{unit,decimal};
}
