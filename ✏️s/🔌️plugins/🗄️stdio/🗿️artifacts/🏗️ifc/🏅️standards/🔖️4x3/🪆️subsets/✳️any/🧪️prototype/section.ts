/** ✂️ Display-only clipping against an axis-aligned section plane. */
export type SectionPoint=readonly [number,number,number];
export type SectionTriangleInput=readonly [SectionPoint,SectionPoint,SectionPoint];
export interface SectionPlane {axis:"x"|"y"|"z";offset:number;side:"positive"|"negative"}
export interface SectionVertex {position:[number,number,number];barycentric:[number,number,number]}
export type SectionTriangle=[SectionVertex,SectionVertex,SectionVertex];
type Classified={vertex:SectionVertex;distance:number};
const nondegenerate=(a:SectionPoint,b:SectionPoint,c:SectionPoint):boolean=>{
 const u=b.map((value,i)=>value-a[i]!),v=c.map((value,i)=>value-a[i]!);if([...u,...v].some(value=>!Number.isFinite(value)))throw new RangeError("Section triangle differences must be finite");const uscale=Math.max(...u.map(Math.abs)),vscale=Math.max(...v.map(Math.abs));if(uscale===0||vscale===0)return false;const x=u.map(value=>value/uscale),y=v.map(value=>value/vscale);return x[1]!*y[2]!-x[2]!*y[1]!==0||x[2]!*y[0]!-x[0]!*y[2]!==0||x[0]!*y[1]!-x[1]!*y[0]!==0;
};
/** 📐️ Retain the requested closed half-space; barycentric coordinates address the original three corners. */
export function clipSectionTriangle(triangle:SectionTriangleInput,plane:SectionPlane):SectionTriangle[]{
 if(!Array.isArray(triangle)||triangle.length!==3||triangle.some(point=>!Array.isArray(point)||point.length!==3||point.some(value=>!Number.isFinite(value))))throw new TypeError("Three finite section points are required");
 if(!plane||!["x","y","z"].includes(plane.axis)||!["positive","negative"].includes(plane.side)||!Number.isFinite(plane.offset))throw new TypeError("A finite axis-aligned section plane is required");
 if(!nondegenerate(triangle[0],triangle[1],triangle[2]))return[];const axis=plane.axis==="x"?0:plane.axis==="y"?1:2,sign=plane.side==="positive"?1:-1;
 const input:Classified[]=triangle.map((point,index)=>{const distance=sign*(point[axis]-plane.offset);if(!Number.isFinite(distance))throw new RangeError("Section plane distance must be finite");const barycentric:[number,number,number]=[0,0,0];barycentric[index]=1;return{distance,vertex:{position:[...point],barycentric}};});
 const crossing=(a:Classified,b:Classified):Classified=>{const left=Math.abs(a.distance),right=Math.abs(b.distance),scale=Math.max(left,right),x=left/scale,y=right/scale,t=x/(x+y);if(!(t>0&&t<1))throw new RangeError("Section intersection is not representable");const mix=(p:readonly number[],q:readonly number[])=>p.map((value,i)=>{const delta=q[i]!-value;return Number.isFinite(delta)?value+delta*t:value*(1-t)+q[i]!*t;}) as [number,number,number],position=mix(a.vertex.position,b.vertex.position),barycentric=mix(a.vertex.barycentric,b.vertex.barycentric);if(position.some(value=>!Number.isFinite(value)))throw new RangeError("Section intersection must be finite");position[axis]=plane.offset;return{distance:0,vertex:{position,barycentric}};};
 const polygon:Classified[]=[];let previous=input[2]!;for(const current of input){if(current.distance>=0){if(previous.distance<0&&current.distance>0)polygon.push(crossing(previous,current));polygon.push(current);}else if(previous.distance>0)polygon.push(crossing(previous,current));previous=current;}
 const result:SectionTriangle[]=[];for(let i=1;i+1<polygon.length;i++){const a=polygon[0]!.vertex,b=polygon[i]!.vertex,c=polygon[i+1]!.vertex;if(nondegenerate(a.position,b.position,c.position))result.push([a,b,c]);}return result;
}
