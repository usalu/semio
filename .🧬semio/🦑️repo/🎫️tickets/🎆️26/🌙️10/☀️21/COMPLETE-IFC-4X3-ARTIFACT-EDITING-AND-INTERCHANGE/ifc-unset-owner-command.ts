import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const {inspectScalarProperties,editPropertyScalar}=await import(root+"/🧪️prototype/properties.ts");
const {runIfcIoSteps}=await import(root+"/🚪️io/control.ts"),{ifc4x3Catalog}=await import(root+"/🧬️schema/📚️catalog/🟦️.ts");
const {checkIfcValueDomainSteps}=await import(resolve(root,"🧪️prototype","../../../../../📚️catalog/⚖️domain/🟦️.ts"));
const kinds:Record<string,"text"|"integer"|"real"|"boolean">={IFCLABEL:"text",IFCIDENTIFIER:"text",IFCTEXT:"text",IFCINTEGER:"integer",IFCREAL:"real",IFCBOOLEAN:"boolean",IFCLOGICAL:"boolean"};
export async function transition(history:any, revision:number, product:bigint, id:bigint, change:{kind:"unset"}|{kind:"set";type:string;input:string;locale:"en"|"de"}, control:any={}){
 if(history.revision!==revision)throw Error("property.stale");
 const snapshot=await history.readSnapshot(control);
 const rows=await inspectScalarProperties(snapshot,product,control);
 const row=rows.find((x:any)=>x.id===id);
 if(history.revision!==revision)throw Error("property.stale");
 if(!row||row.quantity||row.shared||row.typeOwner!==undefined||row.unit!==undefined||row.formula!==undefined)throw Error("property.owner");
 let value:any;
 if(change.kind==="unset"){if(row.kind==="unset")throw Error("property.noop");value={kind:"unset"}}
 else {if(row.kind!=="unset")throw Error("property.state");const kind=kinds[change.type];if(!kind)throw Error("property.type");const scalar=editPropertyScalar({type:change.type,kind},change.input,change.locale);await runIfcIoSteps(checkIfcValueDomainSteps(ifc4x3Catalog,{kind:"named",name:change.type},scalar),control,"validate-property-value");value={kind:"typedValue",value:{name:change.type,items:[scalar]}}}
 control.signal?.throwIfAborted();
 if(history.revision!==revision)throw Error("property.stale");
 return history.executeAsync({mutation:"setEntityValue",id,index:row.index,path:[],value},revision,control);
}
