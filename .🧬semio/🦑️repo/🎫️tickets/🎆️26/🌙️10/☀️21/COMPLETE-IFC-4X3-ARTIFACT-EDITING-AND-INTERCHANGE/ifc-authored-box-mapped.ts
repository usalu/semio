/** 🧩 Gives the product its own mapped occurrence of the existing authored box. */
import {makeAuthoredBox} from "./ifc-authored-box.ts";
import {parseIfc4x3Step,writeIfc4x3Step,ifcReal,ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
const ref=(value:bigint)=>({kind:"reference" as const,value}),agg=(value:any[])=>({kind:"aggregate" as const,value}),text=(value:string)=>({kind:"string" as const,value}),unset={kind:"unset" as const};
/** 🔗 Preserves the type's source representation and gives the product a distinct occurrence. */
export async function makeMappedAuthoredBox(){
 const snap=await parseIfc4x3Step(await makeAuthoredBox()),get=(id:bigint)=>{const e=snap.entities.find(x=>x.id===id);if(!e)throw Error("box.identity");return e},origin=get(47n),coords=origin.args[0];
 if(origin.name!=="IFCCARTESIANPOINT"||coords?.kind!=="aggregate"||coords.value.length!==3||coords.value.some(x=>ifcNumber(x)!==0))throw Error("box.origin");
 const shape=get(1002n);if(shape.name!=="IFCPRODUCTDEFINITIONSHAPE")throw Error("box.shape");shape.args[2]=agg([ref(2006n)]);
 snap.entities.push({id:2006n,name:"IFCSHAPEREPRESENTATION",args:[ref(2n),text("Body"),text("MappedRepresentation"),agg([ref(2007n)])]},{id:2007n,name:"IFCMAPPEDITEM",args:[ref(44n),ref(2008n)]},{id:2008n,name:"IFCCARTESIANTRANSFORMATIONOPERATOR3D",args:[unset,unset,ref(47n),ifcReal(1),unset]});
 return writeIfc4x3Step(snap);
}
