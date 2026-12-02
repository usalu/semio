import {expect,test} from "bun:test";
import graphlib from "graphlib";
import cases from "./🎯️target-closure.json";

test("target closure fixtures match an independent graph implementation",()=>{
 const graph=new graphlib.Graph({directed:true});for(const id of ["node-a","node-b","node-c"])graph.setNode(id);graph.setEdge("node-a","node-b","edge-1");graph.setEdge("node-b","node-c","edge-2");
 for(const row of cases){if(!graph.hasNode(row.target)){expect(row.nodes).toBeNull();expect(row.edges).toBeNull();continue;}const nodes=new Set<string>(),pending=[row.target];while(pending.length){const id=pending.pop()!;if(nodes.has(id))continue;nodes.add(id);pending.push(...graph.predecessors(id));}const selected=[...nodes].sort(),edges=graph.edges().filter(edge=>nodes.has(edge.v)&&nodes.has(edge.w)).map(edge=>graph.edge(edge)).sort();expect(selected).toEqual(row.nodes);expect(edges).toEqual(row.edges);}
});
