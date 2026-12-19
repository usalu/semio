import {schemaReferenceClosure,type SchemaReferenceControl,type SchemaReferenceRequest} from "../../📄️source/🔗️closure/🟦️.ts";
import {compileJsonSchemaSubsetResolved,type CompiledJsonSchemaSubset} from "../🟦️.ts";

/** 📍️ Compiles captured documents through the normative Source closure, retaining physical retrieval and declared resource identities. */
export async function compileJsonSchemaSourceSubset(request:SchemaReferenceRequest,control:SchemaReferenceControl):Promise<CompiledJsonSchemaSubset>{
 const dialect=Object.getOwnPropertyDescriptor(request,"dialect")?.value,closure=await schemaReferenceClosure(request,control);if(dialect!=="draft-07")throw Error("The owned schema subset requires draft-07");
 const documents=new Map([closure.root,...closure.documents].map(input=>[input.id,JSON.parse(input.source) as unknown])),references=new Map<unknown,unknown>();
 const at=(id:string,pointer:string):unknown=>{let node=documents.get(id);if(pointer!=="")for(const part of pointer.slice(1).split("/"))node=(node as Record<string,unknown>)[part.replace(/~1/g,"/").replace(/~0/g,"~")];return node;};
 for(const edge of closure.edges){if(!documents.has(edge.origin.id))continue;references.set(at(edge.origin.id,edge.origin.pointer.slice(0,-"/$ref".length)),at(edge.target.id,edge.target.pointer));}
 return compileJsonSchemaSubsetResolved(documents.get(closure.root.id),references);
}
