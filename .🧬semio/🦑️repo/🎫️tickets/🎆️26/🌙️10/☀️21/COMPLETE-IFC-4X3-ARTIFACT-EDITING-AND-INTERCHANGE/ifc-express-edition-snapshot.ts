type Attr = {name:string;derived:boolean;typeExpr:{kind:string;name?:string}};
type Catalog = {schema:string;entities:Record<string,{supertype?:string|null}>;types:Record<string,{kind:string;members:string[]}>};
type Source = {document:{instances:readonly {id:bigint;entities:readonly {typeName:string;arguments:readonly {kind:string;value?:unknown}[]}[]}[]}};

export function captureEnumField(source:Source,catalog:Catalog,attributes:(name:string)=>readonly Attr[]|undefined,id:bigint,expectedEntity:string,field:string,expectedEnum:string){
 const matches=source.document.instances.filter(row=>row.id===id);
 if(matches.length!==1||matches[0]!.entities.length!==1)throw Error("identity");
 const entity=matches[0]!.entities[0]!;if(entity.typeName.toUpperCase()!==expectedEntity)throw Error("entity");
 const declarations=(attributes(expectedEntity)??[]).map((attribute,index)=>({attribute,index})).filter(row=>row.attribute.name.toUpperCase()===field.toUpperCase());
 if(declarations.length!==1)throw Error("declaration");
 const {attribute,index}=declarations[0]!;if(attribute.derived||attribute.typeExpr.kind!=="named"||attribute.typeExpr.name!==expectedEnum)throw Error("type");
 const declaration=catalog.types[expectedEnum],value=entity.arguments[index];
 if(declaration?.kind!=="enum"||value?.kind!=="enum"||typeof value.value!=="string"||!declaration.members.includes(value.value.toUpperCase()))throw Error("value");
 const types:string[]=[],seen=new Set<string>();let current:string|null|undefined=expectedEntity;
 while(current){if(seen.has(current)||seen.size>=64||!catalog.entities[current])throw Error("ancestry");seen.add(current);types.push(current);current=catalog.entities[current]!.supertype;}
 return {id,types,field:field.toUpperCase(),value:value.value.toUpperCase()};
}

export function captureOwnedEnumField(owner:{readonly revision:string;snapshot():Source},catalog:Catalog,attributes:(name:string)=>readonly Attr[]|undefined,id:bigint,expectedEntity:string,field:string,expectedEnum:string){
 const revision=owner.revision,source=owner.snapshot();
 const captured=captureEnumField(source,catalog,attributes,id,expectedEntity,field,expectedEnum);
 if(owner.revision!==revision)throw Error("stale-revision");
 return Object.freeze({...captured,types:Object.freeze(captured.types),revision});
}

type Source4 = {entities:readonly {id:bigint;name:string;complex?:readonly unknown[];args:readonly {kind:string;value?:unknown}[]}[]};
export function captureOwnedIfc4EnumField(owner:{readonly revision:string;snapshot():Source4},catalog:Catalog,attributes:(name:string)=>readonly Attr[]|undefined,id:bigint,expectedEntity:string,field:string,expectedEnum:string){
 const revision=owner.revision,source=owner.snapshot(),rows=source.entities.filter(row=>row.id===id);
 if(rows.length!==1||rows[0]!.complex?.length||rows[0]!.name.toUpperCase()!==expectedEntity)throw Error("identity");
 const declarations=(attributes(expectedEntity)??[]).map((attribute,index)=>({attribute,index})).filter(row=>row.attribute.name.toUpperCase()===field.toUpperCase());
 if(declarations.length!==1)throw Error("declaration");
 const {attribute,index}=declarations[0]!;if(attribute.derived||attribute.typeExpr.kind!=="named"||attribute.typeExpr.name!==expectedEnum)throw Error("type");
 const declaration=catalog.types[expectedEnum],value=rows[0]!.args[index];
 if(declaration?.kind!=="enum"||value?.kind!=="enum"||typeof value.value!=="string"||!declaration.members.includes(value.value.toUpperCase()))throw Error("value");
 const types:string[]=[],seen=new Set<string>();let current:string|null|undefined=expectedEntity;
 while(current){if(seen.has(current)||seen.size>=64||!catalog.entities[current])throw Error("ancestry");seen.add(current);types.push(current);current=catalog.entities[current]!.supertype;}
 if(owner.revision!==revision)throw Error("stale-revision");
 return Object.freeze({id,types:Object.freeze(types),field:field.toUpperCase(),value:value.value.toUpperCase(),revision});
}
