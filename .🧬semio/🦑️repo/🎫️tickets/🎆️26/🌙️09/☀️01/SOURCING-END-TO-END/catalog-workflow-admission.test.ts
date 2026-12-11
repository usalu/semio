import { expect, test } from "bun:test";
import snapshot from "./catalog-workflow.json" with {type:"json"};
import { validateCatalogWorkflowV1 } from "./catalog-workflow-admission.ts";

test("the two-guest admission rejects changed or extra topology and declarations",()=>{
 expect(()=>validateCatalogWorkflowV1(snapshot)).not.toThrow();
 for(const mutate of [
  (d:any)=>{d.graph.edges=[];},
  (d:any)=>{d.graph.edges.push({...d.graph.edges[0],id:"extra"});},
  (d:any)=>{d.graph.edges[0].targetPortId="other";},
  (d:any)=>{d.graph.nodes[1].appId="s.puzzle.puzzle2d@1/*#editor";},
  (d:any)=>{d.graph.nodes[0].outputs[0].spec.mediaType.form="mesh";},
  (d:any)=>{d.graph.nodes[0].artifactRef="";},
  (d:any)=>{d.graph.nodes.push({...d.graph.nodes[0],id:"extra"});},
 ]) {const changed=structuredClone(snapshot);mutate(changed);expect(()=>validateCatalogWorkflowV1(changed)).toThrow();}
});
