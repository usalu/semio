/** 📐 Experimental directed checks with conservative separated edge boxes. */
import {directedTriangleEdges} from "./ifc-ring-directed-edge-overlay.ts";
export function directedSeparatedEdges(source:string){
 source=directedTriangleEdges(source);
 const a="const groups:[number,number,number][][]=[];for(const rows of edgeRows.values()){yield;groups.push(rows);}for(let i=0;i<groups.length;i++)for(let j=i+1;j<groups.length;j++){yield;const left=groups[i]!,right=groups[j]!,[u,v]=left[0]!,[x,y]=right[0]!;if(u===x||u===y||v===x||v===y)continue;";
 const b="const groups:[number,number,number][][]=[],boxes:[number,number,number,number][]=[];for(const rows of edgeRows.values()){yield;groups.push(rows);const a=p(rows[0]![0]),b=p(rows[0]![1]);boxes.push([Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[0],b[0]),Math.max(a[1],b[1])]);}for(let i=0;i<groups.length;i++)for(let j=i+1;j<groups.length;j++){yield;const left=groups[i]!,right=groups[j]!,[u,v]=left[0]!,[x,y]=right[0]!;if(u===x||u===y||v===x||v===y)continue;const a=boxes[i]!,b=boxes[j]!,margin=16*EPS;if(a[2]<b[0]-margin||b[2]<a[0]-margin||a[3]<b[1]-margin||b[3]<a[1]-margin)continue;";
 if(source.split(a).length!==2)throw Error("directed box anchor");return source.replace(a,b);
}
