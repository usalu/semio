/** 📐 Prunes only provably separated triangle pairs before the existing overlap test. */
export function pruneTrianglePairs(source:string){
 const before=' for(let i=0;i<triangles.length;i++)for(let j=i+1;j<triangles.length;j++)for(let a=0;a<3;a++)for(let b=0;b<3;b++){yield;const u=triangles[i]![a]!,v=triangles[i]![(a+1)%3]!,x=triangles[j]![b]!,y=triangles[j]![(b+1)%3]!;if(u===x||u===y||v===x||v===y)continue;if(intersects(p(u),p(v),p(x),p(y)))fail(\'polygon-triangles-overlap\');}';
 const after=` const boxes:[number,number,number,number][]=[];for(const triangle of triangles){yield;const a=p(triangle[0]),b=p(triangle[1]),c=p(triangle[2]);boxes.push([Math.min(a[0],b[0],c[0]),Math.min(a[1],b[1],c[1]),Math.max(a[0],b[0],c[0]),Math.max(a[1],b[1],c[1])]);}
 for(let i=0;i<triangles.length;i++)for(let j=i+1;j<triangles.length;j++){yield;const a=boxes[i]!,b=boxes[j]!;if(a[2]<b[0]-EPS||b[2]<a[0]-EPS||a[3]<b[1]-EPS||b[3]<a[1]-EPS)continue;for(let x=0;x<3;x++)for(let y=0;y<3;y++){yield;const u=triangles[i]![x]!,v=triangles[i]![(x+1)%3]!,w=triangles[j]![y]!,z=triangles[j]![(y+1)%3]!;if(u===w||u===z||v===w||v===z)continue;if(intersects(p(u),p(v),p(w),p(z)))fail('polygon-triangles-overlap');}}
`;
 if(source.split(before).length!==2)throw Error("triangle overlap anchor changed");return source.replace(before,after);
}
