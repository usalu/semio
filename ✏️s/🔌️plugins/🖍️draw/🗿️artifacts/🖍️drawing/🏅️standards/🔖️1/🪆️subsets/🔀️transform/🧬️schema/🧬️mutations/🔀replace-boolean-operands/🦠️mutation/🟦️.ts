/** 🔀️ Ordered Boolean operand replacement. */
export interface ReplaceBooleanOperands {readonly layerId:string;readonly operands:readonly string[]}
type Node={readonly id:string;readonly kind:string;readonly children?:readonly (Node|string)[]};
type Document={readonly layers:readonly Node[]};
function index(document:Document):Map<string,Node>{
 const nodes=new Map<string,Node>(),stack=[...document.layers];
 while(stack.length){const node=stack.pop()!;if(nodes.has(node.id))throw Error("Duplicate layer identity");nodes.set(node.id,node);if(node.kind==="group")for(const child of node.children??[]){if(typeof child==="string")throw Error("Invalid group child");stack.push(child);}}
 return nodes;
}
function admit(nodes:Map<string,Node>,mutation:ReplaceBooleanOperands):void {
 const target=nodes.get(mutation.layerId);if(target?.kind!=="boolean")throw Error("Boolean target missing or wrong kind");
 const indegree=new Map([...nodes.keys()].map(id=>[id,0])),edges=new Map<string,string[]>();
 for(const [id,node] of nodes){const children=node.kind==="boolean"?(id===mutation.layerId?mutation.operands:node.children??[]):node.kind==="group"?node.children??[]:[];const refs=children.map(child=>typeof child==="string"?child:child.id);for(const ref of refs){if(!nodes.has(ref))throw Error("Boolean operand missing");indegree.set(ref,indegree.get(ref)!+1);}edges.set(id,refs);}
 const queue=[...indegree].filter(([,n])=>n===0).map(([id])=>id);let seen=0;for(let i=0;i<queue.length;i++){seen++;for(const ref of edges.get(queue[i]!)!){const next=indegree.get(ref)!-1;indegree.set(ref,next);if(next===0)queue.push(ref);}}
 if(seen!==nodes.size)throw Error("Boolean or group dependency cycle");
}
/** 🩹️ Validates the whole graph before producing a replacement snapshot. */
export function applyBooleanOperands<T extends Document>(document:T,mutation:ReplaceBooleanOperands):T {
 const nodes=index(document);admit(nodes,mutation);
 const visit=(node:Node):Node=>node.id===mutation.layerId?{...node,children:[...mutation.operands]}:node.kind==="group"?{...node,children:(node.children??[]).map(child=>typeof child==="string"?child:visit(child))}:node;
 return {...document,layers:document.layers.map(visit)};
}
/** ↩️ Captures the exact original ordered operand list. */
export function inverseBooleanOperands(document:Document,mutation:ReplaceBooleanOperands):ReplaceBooleanOperands {
 const node=index(document).get(mutation.layerId);if(node?.kind!=="boolean")throw Error("Boolean target missing or wrong kind");return {layerId:mutation.layerId,operands:(node.children??[]).map(child=>{if(typeof child!=="string")throw Error("Invalid Boolean operand");return child;})};
}
