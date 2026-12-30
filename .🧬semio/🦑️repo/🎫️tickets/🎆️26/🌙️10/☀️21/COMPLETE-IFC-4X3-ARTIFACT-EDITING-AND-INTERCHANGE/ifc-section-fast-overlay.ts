import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const sectionFile=resolve(root,"section.ts"),renderFile=resolve(root,"render.ts");
function replace(input:string,a:string,b:string):string{if(input.split(a).length!==2)throw Error("Section fast anchor: "+a.slice(0,100));return input.replace(a,b);}
export function sectionFastSource(input:string):string{
 const a=input.indexOf('const nondegenerate='),b=input.indexOf(' const crossing=',a),end=input.lastIndexOf('\n}');if(a<0||b<0||end<b)throw Error('Section fast bounds');
 const prefix=`const nondegenerate=(a:SectionPoint,b:SectionPoint,c:SectionPoint):boolean=>{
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
`;
 const suffix=`\n}\n/** ✂️ Preserve the public barycentric clipping result for all callers. */
export function clipSectionTriangle(triangle:SectionTriangleInput,plane:SectionPlane):SectionTriangle[]{
 const result=prepareSectionTriangle(triangle,plane);if(result==="discarded")return[];if(result!=="retained")return result;
 return [[0,1,2].map(index=>{const barycentric:[number,number,number]=[0,0,0];barycentric[index]=1;return{position:[...triangle[index]!] as [number,number,number],barycentric};}) as SectionTriangle];
}\n`;
 return input.slice(0,a)+prefix+input.slice(b,end)+suffix;
}
export function renderFastSource(input:string):string{
 input=replace(input,'import { clipSectionTriangle, type SectionPlane } from "./section.ts";','import { clipSectionTriangle, prepareSectionTriangle, type SectionPlane } from "./section.ts";');
 return replace(input,'        for (const clipped of clipSectionTriangle(source, section)) {',`        const prepared = texture ? clipSectionTriangle(source, section) : prepareSectionTriangle(source, section);
        if (prepared === "retained") faces.push({ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index, uv: undefined });
        if (typeof prepared !== "string") for (const clipped of prepared) {`);
}
export function register(){const pins=new Map([[sectionFile,'6ca242fac1dec1a3501cc50f2d5207b02db8ed0f147cbe607f55af6e66d3bf62'],[renderFile,'557be932ce1df4064cc1f219450533d77c738585e76d423535aabc537af2a1a5']]);const read=(path:string)=>{const source=readFileSync(path,'utf8');if(createHash('sha256').update(source).digest('hex')!==pins.get(path))throw Error('Section fast preimage changed: '+path);return source;};const sources=new Map([[sectionFile,sectionFastSource(read(sectionFile))],[renderFile,renderFastSource(read(renderFile))]]);plugin({name:'section-fast',setup(build){for(const [path,content] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents:content,loader:'ts',resolveDir:dirname(path)}));}}});}
