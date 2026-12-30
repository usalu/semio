/** ✂️ Display-only clipping against an axis-aligned section plane. */
export type SectionPoint=readonly [number,number,number];
export type SectionTriangleInput=readonly [SectionPoint,SectionPoint,SectionPoint];
export interface SectionPlane {axis:"x"|"y"|"z";offset:number;side:"positive"|"negative"}
export interface SectionVertex {position:[number,number,number];barycentric:[number,number,number]}
export type SectionTriangle=[SectionVertex,SectionVertex,SectionVertex];
type Classified={vertex:SectionVertex;distance:number};
const nondegenerate=(a:SectionPoint,b:SectionPoint,c:SectionPoint):boolean=>{
 const ux=b[0]-a[0],uy=b[1]-a[1],uz=b[2]-a[2],vx=c[0]-a[0],vy=c[1]-a[1],vz=c[2]-a[2];
 if(!Number.isFinite(ux)||!Number.isFinite(uy)||!Number.isFinite(uz)||!Number.isFinite(vx)||!Number.isFinite(vy)||!Number.isFinite(vz))throw new RangeError("Section triangle differences must be finite");
 const us=Math.max(Math.abs(ux),Math.abs(uy),Math.abs(uz)),vs=Math.max(Math.abs(vx),Math.abs(vy),Math.abs(vz));if(us===0||vs===0)return false;
 const x=ux/us,y=uy/us,z=uz/us,p=vx/vs,q=vy/vs,r=vz/vs;return y*r-z*q!==0||z*p-x*r!==0||x*q-y*p!==0;
};
/** 📐️ Classify one validated triangle and clip only a crossing. */
export function prepareSectionTriangle(triangle:SectionTriangleInput,plane:SectionPlane):"retained"|"discarded"|SectionTriangle[]{
 if(!Array.isArray(triangle)||triangle.length!==3||triangle.some(point=>!Array.isArray(point)||point.length!==3||point.some(value=>!Number.isFinite(value))))throw new TypeError("Three finite section points are required");
 if(!plane||!["x","y","z"].includes(plane.axis)||!["positive","negative"].includes(plane.side)||!Number.isFinite(plane.offset))throw new TypeError("A finite axis-aligned section plane is required");
 if(!nondegenerate(triangle[0],triangle[1],triangle[2]))return "discarded";const axis=plane.axis==="x"?0:plane.axis==="y"?1:2,sign=plane.side==="positive"?1:-1;
 const d0=sign*(triangle[0][axis]-plane.offset),d1=sign*(triangle[1][axis]-plane.offset),d2=sign*(triangle[2][axis]-plane.offset);if(!Number.isFinite(d0)||!Number.isFinite(d1)||!Number.isFinite(d2))throw new RangeError("Section plane distance must be finite");
 if(d0>=0&&d1>=0&&d2>=0)return "retained";if(d0<=0&&d1<=0&&d2<=0)return "discarded";
 const distances=[d0,d1,d2],input:Classified[]=triangle.map((point,index)=>{const barycentric:[number,number,number]=[0,0,0];barycentric[index]=1;return{distance:distances[index]!,vertex:{position:[...point],barycentric}};});
 const crossing=(a:Classified,b:Classified):Classified=>{const left=Math.abs(a.distance),right=Math.abs(b.distance),scale=Math.max(left,right),x=left/scale,y=right/scale,t=x/(x+y);if(!(t>0&&t<1))throw new RangeError("Section intersection is not representable");const mix=(p:readonly number[],q:readonly number[])=>p.map((value,i)=>{const delta=q[i]!-value;return Number.isFinite(delta)?value+delta*t:value*(1-t)+q[i]!*t;}) as [number,number,number],position=mix(a.vertex.position,b.vertex.position),barycentric=mix(a.vertex.barycentric,b.vertex.barycentric);if(position.some(value=>!Number.isFinite(value)))throw new RangeError("Section intersection must be finite");position[axis]=plane.offset;return{distance:0,vertex:{position,barycentric}};};
 const polygon:Classified[]=[];let previous=input[2]!;for(const current of input){if(current.distance>=0){if(previous.distance<0&&current.distance>0)polygon.push(crossing(previous,current));polygon.push(current);}else if(previous.distance>0)polygon.push(crossing(previous,current));previous=current;}
 const result:SectionTriangle[]=[];for(let i=1;i+1<polygon.length;i++){const a=polygon[0]!.vertex,b=polygon[i]!.vertex,c=polygon[i+1]!.vertex;if(nondegenerate(a.position,b.position,c.position))result.push([a,b,c]);}return result;
}
/** ✂️ Preserve the public barycentric clipping result for all callers. */
export function clipSectionTriangle(triangle:SectionTriangleInput,plane:SectionPlane):SectionTriangle[]{
 const result=prepareSectionTriangle(triangle,plane);if(result==="discarded")return[];if(result!=="retained")return result;
 return [[0,1,2].map(index=>{const barycentric:[number,number,number]=[0,0,0];barycentric[index]=1;return{position:[...triangle[index]!] as [number,number,number],barycentric};}) as SectionTriangle];
}
