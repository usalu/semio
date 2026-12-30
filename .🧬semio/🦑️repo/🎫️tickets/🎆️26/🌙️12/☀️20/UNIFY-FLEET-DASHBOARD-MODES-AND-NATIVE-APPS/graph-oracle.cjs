const {Graph,alg}=require("graphlib");
const assert=require("node:assert/strict");
const path=require("node:path");
const exec=require("node:child_process").execFileSync;
const {dag}=JSON.parse(exec(path.join(__dirname,"🗑️generated/target/debug/semio"),["cli","codebase"],{maxBuffer:32*1024*1024,timeout:60000}));
const graph=new Graph(),condensed=new Graph(),nodes=new Map(dag.map(n=>[n.id,n]));
assert.equal(nodes.size,dag.length);
for(const n of dag){
 graph.setNode(n.id);
 condensed.setNode(n.component);
 for(const id of n.dependencies){
  const dep=nodes.get(id);assert(dep);
  graph.setEdge(id,n.id);
  if(dep.component!==n.component)condensed.setEdge(dep.component,n.component);
 }
}
assert(alg.isAcyclic(condensed));
const parts=alg.tarjan(graph);
assert.equal(parts.length,condensed.nodeCount());
for(const part of parts){
 assert.equal(new Set(part.map(k=>nodes.get(k).component)).size,1);
 for(const id of part)assert.equal(nodes.get(id).cycle,part.length>1||graph.hasEdge(id,id));
}
const sums=new Map();
for(const id of alg.topsort(condensed)){
 const n=nodes.get(id);
 const weights=condensed.predecessors(id).map(v=>sums.get(v));
 const duration=!n.cycle&&n.history&&weights.every(Number.isFinite)?Math.max(0,...weights)+n.history.medianMs:null;
 sums.set(id,duration);
 assert.equal(n.estimateMs,duration);
 if(duration!=null){
  assert.equal(n.critical.at(-1),id);
  assert.equal(n.critical.reduce((s,k)=>s+nodes.get(k).history.medianMs,0),duration);
  n.critical.slice(1).forEach((next,i)=>assert(graph.hasEdge(n.critical[i],next)));
 }
}
console.log("Graphlib verified",graph.nodeCount(),"packages",graph.edgeCount(),"edges",parts.length,"components and",Array.from(sums.values()).filter(Number.isFinite).length,"rebuild paths");
