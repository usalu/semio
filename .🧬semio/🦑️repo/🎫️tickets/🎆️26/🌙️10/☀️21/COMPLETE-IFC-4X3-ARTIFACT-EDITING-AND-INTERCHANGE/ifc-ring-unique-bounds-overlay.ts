/** 📐 Experimental tolerant edge AABB pruning, pending numerical proof. */
import {uniqueTriangleEdges} from "./ifc-ring-unique-edge-overlay.ts";
export function uniqueBoundedEdges(source:string){
 source=uniqueTriangleEdges(source);
 const a="const edges=new Map<string,number>(),edgePairs:[number,number][]=[];",b="const edges=new Map<string,number>(),edgePairs:[number,number][]=[],edgeBoxes:[number,number,number,number][]=[];";
 const c="if(!edges.has(key))edgePairs.push([u,v]);",d="if(!edges.has(key)){edgePairs.push([u,v]);const a=p(u),b=p(v);edgeBoxes.push([Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[0],b[0]),Math.max(a[1],b[1])]);}";
 const e="if(u===x||u===y||v===x||v===y)continue;if(intersects(p(u),p(v),p(x),p(y)))fail('polygon-triangles-overlap');",f="if(u===x||u===y||v===x||v===y)continue;const a=edgeBoxes[i]!,b=edgeBoxes[j]!;if(a[2]<b[0]-EPS||b[2]<a[0]-EPS||a[3]<b[1]-EPS||b[3]<a[1]-EPS)continue;if(intersects(p(u),p(v),p(x),p(y)))fail('polygon-triangles-overlap');";
 for(const [old,next] of [[a,b],[c,d],[e,f]]){if(source.split(old).length!==2)throw Error("edge box anchor");source=source.replace(old,next)}return source;
}
