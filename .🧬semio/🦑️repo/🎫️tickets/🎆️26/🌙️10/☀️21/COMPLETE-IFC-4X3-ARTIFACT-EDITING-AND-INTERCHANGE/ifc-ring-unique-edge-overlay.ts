/** 📐 Check each unique disjoint mesh-edge pair once, retaining the existing overlap predicate. */
export function uniqueTriangleEdges(source:string){
 const a="const edges=new Map<string,number>();",b="const edges=new Map<string,number>(),edgePairs:[number,number][]=[];";
 const c="const key=edgeKey(triangle[at]!,triangle[(at+1)%3]!);edges.set(key,(edges.get(key)??0)+1);",d="const u=triangle[at]!,v=triangle[(at+1)%3]!,key=edgeKey(u,v);if(!edges.has(key))edgePairs.push([u,v]);edges.set(key,(edges.get(key)??0)+1);";
 const e=` for(let i=0;i<triangles.length;i++)for(let j=i+1;j<triangles.length;j++)for(let a=0;a<3;a++)for(let b=0;b<3;b++){yield;const u=triangles[i]![a]!,v=triangles[i]![(a+1)%3]!,x=triangles[j]![b]!,y=triangles[j]![(b+1)%3]!;if(u===x||u===y||v===x||v===y)continue;if(intersects(p(u),p(v),p(x),p(y)))fail('polygon-triangles-overlap');}`;
 const f=` for(let i=0;i<edgePairs.length;i++)for(let j=i+1;j<edgePairs.length;j++){yield;const[u,v]=edgePairs[i]!,[x,y]=edgePairs[j]!;if(u===x||u===y||v===x||v===y)continue;if(intersects(p(u),p(v),p(x),p(y)))fail('polygon-triangles-overlap');}`;
 for(const [old,next] of [[a,b],[c,d],[e,f]]){if(source.split(old).length!==2)throw Error("unique edge anchor");source=source.replace(old,next)}return source;
}
