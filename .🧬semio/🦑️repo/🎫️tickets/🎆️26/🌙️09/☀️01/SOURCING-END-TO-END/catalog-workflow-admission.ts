import { strict as assert } from "node:assert";

/** 🧭️ Admits only the intended two-guest Sourcing → Puzzle media edge and archive references. */
export function validateCatalogWorkflowV1(value: any): void {
 assert.ok(value && value.schema === "os.workflow" && value.graph?.schema === "workflow.graph");
 assert.ok(Array.isArray(value.graph.nodes) && Array.isArray(value.graph.edges));
 const port = (node: any, side: "inputs" | "outputs") => {
  assert.ok(Array.isArray(node[side]));
  return node[side].map((row: any) => ({id:row.id, spec:{id:row.spec?.id, direction:row.spec?.direction, mediaType:row.spec?.mediaType, kindId:row.spec?.kindId, required:row.spec?.required, multiplicity:row.spec?.multiplicity}}));
 };
 const nodes = value.graph.nodes.map((node: any) => ({id:node.id, pluginId:node.pluginId, appId:node.appId, artifactRef:node.artifactRef, configRef:node.configRef, inputs:port(node,"inputs"), outputs:port(node,"outputs")}));
 const mediaType = {class:"kit",form:"type"};
 assert.deepEqual(nodes, [
  {id:"sourcing",pluginId:"sourcing",appId:"s.sourcing.curation@1/*#editor",artifactRef:"artifacts/sourcing",configRef:"config/sourcing",inputs:[],outputs:[{id:"sourcing:catalog:out:out",spec:{id:"catalog:out",direction:"out",mediaType,kindId:"kit.catalog",required:false,multiplicity:"many"}}]},
  {id:"puzzle",pluginId:"puzzle",appId:"s.puzzle.puzzle3d@1/*#editor",artifactRef:"artifacts/puzzle",configRef:"config/puzzle",inputs:[{id:"puzzle:kit:in:in",spec:{id:"kit:in",direction:"in",mediaType,kindId:"kit.catalog",required:false,multiplicity:"many"}}],outputs:[]},
 ]);
 assert.deepEqual(value.graph.edges, [{id:"catalog-edge",sourceNodeId:"sourcing",sourcePortId:"sourcing:catalog:out:out",targetNodeId:"puzzle",targetPortId:"puzzle:kit:in:in",contract:{kindId:"kit.catalog",mediaType,wire:{kind:"document",schema:"kit.catalog"},conversion:null}}]);
 for(const key of ["parameters","parameter_bindings","inputs","input_bindings","output_bindings"]) assert.deepEqual(value[key], [], `Unexpected workflow ${key}`);
}
