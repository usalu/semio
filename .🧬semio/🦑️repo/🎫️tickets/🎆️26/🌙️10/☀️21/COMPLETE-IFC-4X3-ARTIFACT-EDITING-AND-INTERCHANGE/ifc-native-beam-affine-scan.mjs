import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const [vector]=JSON.parse(await readFile(new URL("./ifc-native-beam-affine-cases.json",import.meta.url),"utf8"));
const indices={IFCBEAM:[5],IFCSHAPEREPRESENTATION:[0],IFCEXTRUDEDAREASOLID:[1,2],IFCRECTANGLEPROFILEDEF:[2],IFCLOCALPLACEMENT:[0,1],IFCGEOMETRICREPRESENTATIONCONTEXT:[4],IFCGEOMETRICREPRESENTATIONSUBCONTEXT:[6],IFCAXIS2PLACEMENT3D:[0,1,2],IFCAXIS2PLACEMENT2D:[0,1],IFCCARTESIANPOINT:[],IFCDIRECTION:[]};
function* closure(nodes,roots){
 const ids=[],seen=new Set();for(const id of roots){if(!seen.has(id)){seen.add(id);ids.push(id);}}
 for(let n=0;n<ids.length;n++){
  let found=null;for(const row of nodes){yield; if(row.id===ids[n]){if(found)throw Error("duplicate");found=row;}}
  if(!found)throw Error("missing");if(!(found.type in indices))throw Error("unsupported");
  for(const i of indices[found.type]){const id=found.args[i];if(id==null)continue;if(!Number.isSafeInteger(id)||id<1)throw Error("reference");if(!seen.has(id)){if(ids.length===256)throw Error("limit");seen.add(id);ids.push(id);}}
 }
 return ids;
}
const nodes=structuredClone(vector.nodes);for(let id=100;id<800;id++)nodes.push({id,type:"IFCGROUP",args:[]});const roots=[vector.beam,vector.body,vector.solid,vector.profile],work=closure(nodes,roots);let steps=0,result;while(true){const next=work.next();if(next.done){result=next.value;break;}steps++;}assert.ok(steps>nodes.length);assert.equal(result.length,vector.nodes.length);
const duplicate=closure([...nodes,nodes.find(n=>n.id===33)],roots);assert.throws(()=>{while(!duplicate.next().done){}},/duplicate/);
const missing=closure(nodes.filter(n=>n.id!==33),roots);assert.throws(()=>{while(!missing.next().done){}},/missing/);
const cancelled=closure(nodes,roots);for(let i=0;i<300;i++)assert.equal(cancelled.next().done,false);cancelled.return();assert.equal(cancelled.next().done,true);
const sorted=[...nodes].sort((a,b)=>a.id-b.id),strict=rows=>rows.every((row,i)=>i===0||rows[i-1].id<row.id);assert.ok(strict(sorted));assert.ok(!strict([...sorted].reverse()));const duplicates=[...sorted,sorted.at(-1)];assert.ok(!strict(duplicates));let comparisons=0;for(const id of result){let lo=0,hi=sorted.length,found=false;while(lo<hi){const mid=lo+Math.floor((hi-lo)/2);comparisons++;if(sorted[mid].id===id){found=true;break}if(sorted[mid].id<id)lo=mid+1;else hi=mid;}assert.ok(found);}assert.ok(comparisons<steps);
console.log(JSON.stringify({modelRows:nodes.length,closureRows:result.length,linearComparisons:steps,binaryComparisons:comparisons,unsortedFallback:true,duplicateFallback:true,duplicate:true,missing:true,cancelled:true}));
