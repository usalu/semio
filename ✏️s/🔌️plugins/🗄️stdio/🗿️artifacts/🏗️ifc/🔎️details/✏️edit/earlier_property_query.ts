export type PropertyOwnership = {kind:"occurrence"; relation:bigint} | {kind:"type"; type:bigint; viaRelation?:bigint};
export type PropertyValue = {kind:"label"; value:string} | {kind:"scalar"; type:string; value:string} | {kind:"unset"} | {kind:"unsupported"};
export type PropertyRow = {ownership:PropertyOwnership; set:bigint; property:bigint; setName:string; name:string; value:PropertyValue; editable:boolean};
export type PropertyQueryRequest = {product:bigint; requestId:string; revision:string};
export type PropertyQueryResult = {kind:"properties"; requestId:string; revision:string; product:bigint; rows:PropertyRow[]; truncated:false};
export interface PropertyQueryGraph<V> {
 readonly standard:"IFC4"|"IFC2X3";readonly length:number;
 readonly values:{reference(value:V|undefined):bigint|undefined;text(value:V|undefined):string|undefined;aggregate(value:V|undefined):readonly V[]|undefined;typed(value:V|undefined):{name:string;items:readonly V[]}|undefined;unset(value:V|undefined):boolean;enumeration(value:V|undefined):string|undefined;integer(value:V|undefined):bigint|undefined};
 sourceIdentity():object;header():{fileDescription:readonly V[];fileName:readonly V[];fileSchema:readonly V[]};
 entity(index:number):{id:bigint;name:string;args:readonly V[];constituentCount:number}|undefined;
 constituent(index:number,part:number):{name:string;args:readonly V[]}|undefined;
}
export interface PropertyQueryCatalog {
 attributes(name:string):readonly {name:string;derived:boolean;typeExpr:{kind:string;name?:string;aggregate?:string;lower?:number|null;item?:{kind:string;name?:string}}}[]|undefined;
 subtype(actual:string,expected:string):boolean;
}
export type PropertyQueryLimits = {entities:number; work:number; depth:number; container:number; rows:number; text:number; chunk:number};
export const DEFAULT_PROPERTY_QUERY_LIMITS:Readonly<PropertyQueryLimits> = Object.freeze({entities:1000000,work:4000000,depth:64,container:65536,rows:4096,text:1048576,chunk:256});
const maxId=18446744073709551615n;
type Entity<V> = NonNullable<ReturnType<PropertyQueryGraph<V>["entity"]>>;
type Source = {ownership:PropertyOwnership; set:bigint; exclusive:boolean};
/** 🔎 Inspect one product under a captured edition source and owner revision. */
export async function queryEarlierProperties<V>(graph:PropertyQueryGraph<V>,catalog:PropertyQueryCatalog,request:PropertyQueryRequest,revision:()=>string,signal:AbortSignal,yieldControl:()=>Promise<void>,progress:(work:number,limit:number,retained:number)=>void=()=>{},limits:Readonly<PropertyQueryLimits>=DEFAULT_PROPERTY_QUERY_LIMITS):Promise<PropertyQueryResult>{
 request={product:request.product,requestId:request.requestId,revision:request.revision};
 limits={entities:limits.entities,work:limits.work,depth:limits.depth,container:limits.container,rows:limits.rows,text:limits.text,chunk:limits.chunk};
 const source=graph.sourceIdentity(),length=graph.length;
 if(!Number.isSafeInteger(length)||length<1||length>limits.entities||typeof request.product!=="bigint"||request.product<=0n||request.product>maxId||typeof request.requestId!=="string"||!request.requestId||typeof request.revision!=="string"||!request.revision||(Object.keys(DEFAULT_PROPERTY_QUERY_LIMITS) as (keyof PropertyQueryLimits)[]).some(key=>!Number.isSafeInteger(limits[key])||limits[key]<1||limits[key]>DEFAULT_PROPERTY_QUERY_LIMITS[key]))throw Error("ifc.properties.request");
 const check=()=>{signal.throwIfAborted();if(revision()!==request.revision||graph.sourceIdentity()!==source||graph.length!==length)throw Error("ifc.properties.stale");};
 let work=0;
 const checkpoint=():Promise<void>|undefined=>{if(++work>limits.work)throw Error("ifc.properties.limit");if(work%limits.chunk===0){check();progress(work,limits.work,ids.size);return yieldControl().then(check);}};
 const slot=(entity:Entity<V>,name:string,type?:string,aggregate=false):number=>{
  if(entity.name.length>64)throw Error("ifc.properties.declaration");const fields=catalog.attributes(entity.name);if(!fields||fields.length!==entity.args.length)throw Error("ifc.properties.declaration");
  const found=fields.flatMap((field,index)=>field.name===name&&!field.derived?[index]:[]);if(found.length!==1)throw Error("ifc.properties.declaration");
  const index=found[0]!,expr=fields[index]!.typeExpr;
  if(type&&(aggregate?expr.kind!=="aggregate"||expr.aggregate!=="SET"||expr.lower!==1||expr.item?.kind!=="named"||expr.item.name!==type:expr.kind!=="named"||expr.name!==type))throw Error("ifc.properties.declaration");return index;
 };
 const ids=new Map<bigint,number>(),targets=new Set<bigint>(),direct:Source[]=[],typeLinks:{type:bigint; relation:bigint}[]=[];
 const mark=(id:bigint)=>{if(!targets.has(id)){if(targets.size>=limits.rows*4+1)throw Error("ifc.properties.limit");targets.add(id);}};
 const scanTargets=async()=>{const found=new Set<bigint>();for(let i=0;i<length;i++){const entity=graph.entity(i);if(!entity)throw Error("ifc.properties.identity");if(targets.has(entity.id)){if(found.has(entity.id))throw Error("ifc.properties.identity");found.add(entity.id);ids.set(entity.id,i);}const pending=checkpoint();if(pending)await pending;}if(found.size!==targets.size)throw Error("ifc.properties.missing-reference");};
 check();
 const headers=graph.header();
 if(!headers||!Array.isArray(headers.fileDescription)||headers.fileDescription.length!==2||!Array.isArray(headers.fileName)||headers.fileName.length!==7||!Array.isArray(headers.fileSchema)||headers.fileSchema.length!==1)throw Error("ifc.properties.header");
 const headerText=(value:V|undefined)=>graph.values.text(value)!==undefined;
 const headerStrings=async(value:V|undefined)=>{const items=graph.values.aggregate(value);if(!items||items.length<1||items.length>limits.container)return false;for(const item of items){if(!headerText(item))return false;const pending=checkpoint();if(pending)await pending;}return true;};
 if(!await headerStrings(headers.fileDescription[0])||!headerText(headers.fileDescription[1])||![0,1,4,5,6].every(index=>headerText(headers.fileName[index]))||!await headerStrings(headers.fileName[2])||!await headerStrings(headers.fileName[3]))throw Error("ifc.properties.header");
 const schemas=graph.values.aggregate(headers.fileSchema[0]);if(!schemas||schemas.length!==1||graph.values.text(schemas[0])!==graph.standard)throw Error("ifc.properties.header");
 for(let i=0;i<length;i++){
  const entity=graph.entity(i);if(!entity||entity.id<=0n||entity.id>maxId||!Number.isSafeInteger(entity.constituentCount)||entity.constituentCount<1||entity.constituentCount>limits.depth)throw Error("ifc.properties.identity");
  for(let part=0;part<entity.constituentCount;part++){
   const constituent=graph.constituent(i,part);if(!constituent)throw Error("ifc.properties.constituent");
   if(constituent.args.length>limits.container)throw Error("ifc.properties.limit");
   if(constituent.name==="IFCRELDEFINESBYPROPERTIES"||constituent.name==="IFCRELDEFINESBYTYPE"){
    if(entity.constituentCount!==1)throw Error("ifc.properties.complex-relation");
    const relatedType=constituent.name==="IFCRELDEFINESBYTYPE"?"IFCOBJECT":graph.standard==="IFC4"?"IFCOBJECTDEFINITION":"IFCOBJECT";
    const related=graph.values.aggregate(entity.args[slot(entity,"RelatedObjects",relatedType,true)]);
    if(!related||related.length<1||related.length>limits.container)throw Error("ifc.properties.relation");
    let matched=false;const seen=new Set<bigint>();
    for(const value of related){const id=graph.values.reference(value);if(id===undefined||id<=0n||id>maxId||seen.has(id))throw Error("ifc.properties.relation");seen.add(id);if(id===request.product)matched=true;const pending=checkpoint();if(pending)await pending;}
    if(matched){
     if(constituent.name==="IFCRELDEFINESBYPROPERTIES"){
      const target=graph.values.reference(entity.args[slot(entity,"RelatingPropertyDefinition",graph.standard==="IFC4"?"IFCPROPERTYSETDEFINITIONSELECT":"IFCPROPERTYSETDEFINITION")]);if(target===undefined)throw Error("ifc.properties.unsupported-association");
      if(direct.length+typeLinks.length>=limits.rows)throw Error("ifc.properties.limit");direct.push({ownership:{kind:"occurrence",relation:entity.id},set:target,exclusive:related.length===1});
     }else{
      const target=graph.values.reference(entity.args[slot(entity,"RelatingType","IFCTYPEOBJECT")]);if(target===undefined)throw Error("ifc.properties.relation");if(direct.length+typeLinks.length>=limits.rows)throw Error("ifc.properties.limit");typeLinks.push({type:target,relation:entity.id});
     }
     if(direct.length+typeLinks.length>limits.rows)throw Error("ifc.properties.limit");
    }
   }
   const pending=checkpoint();if(pending)await pending;
  }
  const pending=checkpoint();if(pending)await pending;
 }
 mark(request.product);for(const item of direct){mark(item.ownership.kind==="occurrence"?item.ownership.relation:item.ownership.type);mark(item.set);}for(const item of typeLinks){mark(item.type);mark(item.relation);}await scanTargets();
 const get=(id:bigint):Entity<V>=>{const index=ids.get(id),entity=index===undefined?undefined:graph.entity(index);if(!entity)throw Error("ifc.properties.missing-reference");return entity;};
 const product=get(request.product);if(product.name.length>64)throw Error("ifc.properties.product");const productIsType=catalog.subtype(product.name,"IFCTYPEOBJECT");
 if(!catalog.subtype(product.name,"IFCOBJECT")&&!productIsType)throw Error("ifc.properties.product");
 if(productIsType){if(direct.length+typeLinks.length>=limits.rows)throw Error("ifc.properties.limit");typeLinks.push({type:request.product,relation:0n});}
 const sources=[...direct];
 for(const link of typeLinks){
  const type=get(link.type);if(type.constituentCount!==1||type.name.length>64||!catalog.subtype(type.name,"IFCTYPEOBJECT"))throw Error("ifc.properties.type");
  const values=type.args[slot(type,"HasPropertySets")];if(graph.values.unset(values))continue;
  const sets=graph.values.aggregate(values);if(!sets||sets.length>limits.container)throw Error("ifc.properties.type");const seen=new Set<bigint>();
  for(const item of sets){const id=graph.values.reference(item);if(id===undefined||seen.has(id))throw Error("ifc.properties.type");seen.add(id);if(sources.length>=limits.rows)throw Error("ifc.properties.limit");sources.push({ownership:link.relation?{kind:"type",type:link.type,viaRelation:link.relation}:{kind:"type",type:link.type},set:id,exclusive:false});if(sources.length>limits.rows)throw Error("ifc.properties.limit");const pending=checkpoint();if(pending)await pending;}
 }
 for(const item of sources)mark(item.set);await scanTargets();
 let edges=0;
 for(const item of sources){const set=get(item.set),quantity=set.name==="IFCELEMENTQUANTITY";if(set.name!=="IFCPROPERTYSET"&&!quantity)throw Error("ifc.properties.unsupported-set");const members=graph.values.aggregate(set.args[slot(set,quantity?"Quantities":"HasProperties",quantity?"IFCPHYSICALQUANTITY":"IFCPROPERTY",true)]);if(!members||members.length<1||members.length>limits.container)throw Error("ifc.properties.set");for(const member of members){if(edges>=limits.rows)throw Error("ifc.properties.limit");edges++;const id=graph.values.reference(member);if(id===undefined)throw Error("ifc.properties.set");mark(id);const pending=checkpoint();if(pending)await pending;}}
 await scanTargets();
 const rows:PropertyRow[]=[];let textUnits=0;

 for(const item of sources){
  const set=get(item.set),quantity=set.name==="IFCELEMENTQUANTITY";
  if(set.name!=="IFCPROPERTYSET"&&!quantity)throw Error("ifc.properties.unsupported-set");
  const memberType=quantity?"IFCPHYSICALQUANTITY":"IFCPROPERTY",memberName=quantity?"Quantities":"HasProperties";
  const members=graph.values.aggregate(set.args[slot(set,memberName,memberType,true)]);if(!members||members.length<1||members.length>limits.container)throw Error("ifc.properties.set");
  const setName=graph.values.text(set.args[slot(set,"Name")])??"#"+set.id,seen=new Set<bigint>();let membersSimple=true;
  for(const member of members){const id=graph.values.reference(member);if(id===undefined||seen.has(id))throw Error("ifc.properties.set");seen.add(id);const property=get(id);if(property.name.length>64||!catalog.subtype(property.name,memberType))throw Error("ifc.properties.set");if(property.constituentCount!==1)membersSimple=false;const pending=checkpoint();if(pending)await pending;}
  for(const member of members){
   const id=graph.values.reference(member)!;
   const property=get(id);
   const name=graph.values.text(property.args[slot(property,"Name")])??"#"+property.id;
   let value:PropertyValue={kind:"unsupported"};
   if(property.name==="IFCPROPERTYSINGLEVALUE"){
    const raw=property.args[slot(property,"NominalValue","IFCVALUE")],typed=graph.values.typed(raw);
    if(graph.values.unset(raw))value={kind:"unset"};
    else if(typed&&typed.items.length===1){const kind=typed.name.length<=64?typed.name.toUpperCase():"",data=typed.items[0];
     if(kind==="IFCLABEL") {const text=graph.values.text(data);if(text!==undefined){value={kind:"label",value:text};}}
     else if(kind==="IFCTEXT"||kind==="IFCIDENTIFIER") {const text=graph.values.text(data);if(text!==undefined)value={kind:"scalar",type:kind,value:text};}
     else if(kind==="IFCBOOLEAN"||kind==="IFCLOGICAL") {const enumeration=graph.values.enumeration(data);if(enumeration!==undefined&&(kind==="IFCBOOLEAN"?["T","F"]:["T","F","U"]).includes(enumeration))value={kind:"scalar",type:kind,value:enumeration};}
     else if(kind==="IFCINTEGER") {const integer=graph.values.integer(data);if(integer!==undefined)value={kind:"scalar",type:kind,value:integer.toString()};}
    }
   }
   if(rows.length>=limits.rows)throw Error("ifc.properties.limit");
   const textLength=setName.length+name.length+(value.kind==="label"||value.kind==="scalar"?value.value.length:0)+(value.kind==="scalar"?value.type.length:0);
   if(textLength>limits.text-textUnits)throw Error("ifc.properties.limit");textUnits+=textLength;
   rows.push({ownership:item.ownership,set:set.id,property:id,setName,name,value,editable:false});
   const pending=checkpoint();if(pending)await pending;
  }
 }
 check();return {kind:"properties",requestId:request.requestId,revision:request.revision,product:request.product,rows,truncated:false};
}
