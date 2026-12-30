/** 🧮 Bounded exact material tokens captured inside an owner-requested IFC4 decode. */
import {ifc4AttributeDeclarations} from "../🧬️schema/📚️catalog/🟦️.ts";
type Field="LayerThickness"|"OffsetFromReferenceLine"|"ReferenceExtent";
type Token=Readonly<{token:string;bits:bigint}>;
type Entity={id:bigint;name:string;args:readonly {kind:string;value?:unknown}[];complex?:readonly unknown[]};
type RecordValue={kind:string;value?:unknown};
type Instance={id:bigint;entities:readonly {name:string;args:readonly RecordValue[]}[]};
type State={source:string;tokens:Map<bigint,Partial<Record<Field,Token>>>;entries:number;units:number;disabled:boolean;committed:boolean};
const pending=new WeakMap<object,State>();
const specs={IFCMATERIALLAYER:[{field:"LayerThickness" as const,slot:1,domain:"IFCNONNEGATIVELENGTHMEASURE",optional:false}],IFCMATERIALLAYERSETUSAGE:[{field:"OffsetFromReferenceLine" as const,slot:3,domain:"IFCLENGTHMEASURE",optional:false},{field:"ReferenceExtent" as const,slot:4,domain:"IFCPOSITIVELENGTHMEASURE",optional:true}]};
/** 🔒 Request a one-use capture only for the given source and private decoder options. */
export function requestOwnedMaterialTokens<T extends object>(source:string,options:T|undefined){
 const owned={...options},state:State={source,tokens:new Map(),entries:0,units:0,disabled:false,committed:false};pending.set(owned,state);
 return{options:owned,take(){if(!state.committed)throw Error("ifc.material-capture.uncommitted");state.committed=false;return state.tokens}};
}
/** 🧷 Claim only the exact pending owner source; ordinary decoding has no capture. */
export function beginOwnedMaterialTokens(options:object,source:string){const state=pending.get(options);if(!state)return;pending.delete(options);if(state.source!==source)throw Error("ifc.material-capture.source");return state}
/** 📥 Capture only catalog-verified scalar slots while their validated record is converted. */
export function captureOwnedMaterialInstance(state:State,instance:Instance,entity:Entity){
 if(state.disabled||instance.entities.length!==1||instance.id!==entity.id||entity.complex?.length)return;const primary=instance.entities[0]!,spec=specs[primary.name as keyof typeof specs];if(!spec||entity.name!==primary.name)return;
 const fields=ifc4AttributeDeclarations(primary.name);if(!fields||fields.length!==primary.args.length||entity.args.length!==fields.length)return;
 for(const item of spec){const field=fields[item.slot],a=primary.args[item.slot],b=entity.args[item.slot];if(!field||field.name!==item.field||field.derived||field.optional!==item.optional||field.typeExpr.kind!=="named"||field.typeExpr.name!==item.domain||a?.kind!=="real"||typeof a.value!=="string"||a.value.length>4096||b?.kind!=="real"||!b.value||typeof b.value!=="object"||typeof (b.value as {bits?:unknown}).bits!=="bigint")continue;
  if(state.entries+1>12288||state.units+a.value.length>1048576||!state.tokens.has(instance.id)&&state.tokens.size>=4096){state.tokens.clear();state.disabled=true;return}
  const record=state.tokens.get(instance.id)??{};record[item.field]=Object.freeze({token:a.value,bits:(b.value as {bits:bigint}).bits});state.tokens.set(instance.id,record);state.entries++;state.units+=a.value.length;
 }
}
/** ✅ Publish private captures only after the existing decode and validation finish. */
export function finishOwnedMaterialTokens(state:State|undefined){if(!state)return;for(const value of state.tokens.values())Object.freeze(value);state.committed=true;state.source=""}
export type OwnedMaterialTokenField=Field;
export type OwnedMaterialTokens=Map<bigint,Partial<Record<Field,Token>>>;
