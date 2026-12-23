import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { semioSchemaAjvV1,addSemioMutationLeafSchemasV1 } from "@semio-tech/framework/schema/oracles/validator";

/** ♻️ Independent typed-owner accounting retains every declared parent and mutation role. */
export function testRewritingDocumentRetirementOracle(): void {
 const fixture=JSON.parse(readFileSync(new URL("../../../../🧪️tests/🧫️fixtures/♻️retirement/🔣️.json",import.meta.url),"utf8")),specification=JSON.parse(readFileSync(new URL("../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌳️typed/🔣️.json",import.meta.url),"utf8")),schemaOwner=new URL("../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts",import.meta.url),ajv=semioSchemaAjvV1({allErrors:true});
 for(const path of specification.schemaDocuments)ajv.addSchema(JSON.parse(readFileSync(new URL(path,schemaOwner),"utf8")));
 ajv.addSchema(JSON.parse(readFileSync(new URL("../../../🔣️.json",import.meta.url),"utf8")));
 addSemioMutationLeafSchemasV1(ajv,new URL("../../../🧬️mutations",import.meta.url));
 const snapshot=JSON.parse(readFileSync(new URL("../../../📸️snapshot/🔣️.json",import.meta.url),"utf8")),mutation=JSON.parse(readFileSync(new URL("../../../🧬️mutations/🔣️.json",import.meta.url),"utf8"));
 if(!ajv.getSchema(snapshot.$id))ajv.addSchema(snapshot);if(!ajv.getSchema(mutation.$id))ajv.addSchema(mutation);
 
 const text=(value:string|undefined):number=>value===undefined?0:Buffer.byteLength(value,"utf8");
 assert.deepEqual(fixture.snapshots.map((row:any)=>row.id),["empty","nested-properties-and-layout"]);assert.deepEqual(fixture.budgets,[{items:1,bytes:1},{items:3,bytes:5}]);assert.deepEqual(fixture.mutations.map((row:any)=>row.value.mutation),["editWorkingGraph","createRuleNode","changeRuleNode","deleteRuleNode","createRuleEdge","changeRuleEdge","deleteRuleEdge","renameRuleVariable","editCondition","setAssignment","removeAssignment","setParameterSpec","removeParameterSpec","changeStrategy","changeParameterBinding","removeParameterBinding","changeRuleLayoutPoint","removeRuleLayoutPoint","dragRuleNodes","setRuleLayoutPoints"]);
 const property=(value:any):number=>{switch(value.kind){case"null":return 0;case"bool":return 1;case"number":return 8;case"string":return text(value.value);case"array":return value.values.reduce((sum:number,value:any)=>sum+property(value),0);case"object":return Object.entries(value.values).reduce((sum,[key,value])=>sum+text(key)+property(value),0);default:throw Error("retirement property family");}};
 const texts=(values:readonly (string|undefined)[])=>values.reduce((sum,value)=>sum+text(value),0);
 const node=(value:any):number=>texts([value.var,value.kind,value.group,...value.ports.flatMap((port:any)=>[port.id,port.kind])]);
 const edge=(value:any):number=>texts([value.var,value.kind,value.group,value.source.node,value.source.port,value.target.node,value.target.port]);
 const assignment=(value:any):number=>texts([value.var,value.property,value.expression]);
 const rule=(value:any):number=>{assert.equal(value.parameters.length,0,"neutral byte vectors keep parameter enum layout outside this scalar receipt");return value.nodes.reduce((sum:number,value:any)=>sum+node(value),0)+value.edges.reduce((sum:number,value:any)=>sum+edge(value),0)+text(value.condition)+value.assignments.reduce((sum:number,value:any)=>sum+assignment(value),0);};
 const graph=(value:any):number=>{assert.equal(Object.hasOwn(value,"manifest"),false);return text(value.schema)+text(value.name)+text(value.manifestId)+24+text(value.content.childId)+text(value.content.target.artifactId)+text(value.content.target.dialect.artifactKind)+text(value.content.target.dialect.standard)+text(value.content.target.dialect.subset)+text(value.rootNodeId)+text(value.query);};
 for(const row of fixture.snapshots){const value=row.value;assert.equal(graph(value.workingGraph)+rule(value.rule)+Object.entries(value.parameterBindings).reduce((sum,[key,value])=>sum+text(key)+property(value),0)+Object.keys(value.ruleLayout).reduce((sum,key)=>sum+text(key)+16,0),row.bytes);}
 for(const row of fixture.mutations){const value=row.value,placements=(points:readonly{key:string}[])=>points.reduce((sum,point)=>sum+text(point.key)+16,0);const bytes=value.newWorkingGraph!==undefined?graph(value.newWorkingGraph):value.node!==undefined?node(value.node):value.edge!==undefined?edge(value.edge):value.assignment!==undefined?assignment(value.assignment):value.parameter!==undefined?text(value.parameter.name)+property(value.parameter.default):value.points!==undefined?placements(value.points)+texts(value.cleared):value.targets!==undefined?texts(value.targets)+16:texts([value.var,value.property,value.from,value.to,value.name,value.newCondition,value.key])+(value.newValue!==undefined?property(value.newValue):value.newPoint!==undefined?16:0);assert.equal(bytes,row.bytes);}
}
