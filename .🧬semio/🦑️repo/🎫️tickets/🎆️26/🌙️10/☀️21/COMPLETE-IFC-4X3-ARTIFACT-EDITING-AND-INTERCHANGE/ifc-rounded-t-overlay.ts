import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

export const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/polyline.ts");
export const preimage="4491c73172f37dd50f1c720d339afd944d2fec43b3f1dc6dbbf9c88ffd9d125f";
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};

/** 🏗️ Adds only finite tangent inner fillets to the existing T-section. */
export function roundedTSource(s:string){
 s=replace(s,'import type {IfcCurveSampling} from "./control.ts";','import {ifcCircleSegments,type IfcCurveSampling} from "./control.ts";\nimport {circleBasisRadius} from "../../../../../../📐️geometry/⭕️circle/🟦️.ts";');
 s=replace(s,"  const unsupported=channel?['FilletRadius','EdgeRadius','FlangeSlope']:['FilletRadius','FlangeEdgeRadius','WebEdgeRadius','WebSlope','FlangeSlope'];","  const radiusValue=tee?yield* field(profileName,'FilletRadius'):undefined;const radius=radiusValue&&radiusValue.kind!=='unset'?ifcNumber(radiusValue):0;\n  const unsupported=channel?['FilletRadius','EdgeRadius','FlangeSlope']:['FlangeEdgeRadius','WebEdgeRadius','WebSlope','FlangeSlope'];");
 const a=s.indexOf("  const outline=channel"),b=s.indexOf("  rings.push(ring);",a);assert.ok(a>=0&&b>a);
 s=s.slice(0,a)+`  if(!Number.isFinite(radius)||radius<0)throw new IfcStepError('geometry.profile-fillet','A finite nonnegative fillet radius is required');
  const outline=channel
   ? [[-x,-y],[x,-y],[x,-iy],[ix,-iy],[ix,iy],[x,iy],[x,y],[-x,y]]
   : [[-ix,-y],[ix,-y],[ix,iy],[x,iy],[x,y],[-x,y],[-x,iy],[-ix,iy]];
  const ring:number[]=[];
  const append=(px:number,py:number)=>{const point=ifcTransform(profileFrame,[px,py,0]);if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','Profile coordinates exceed finite range');ring.push(points.length);points.push(point);};
  if(tee&&radius>0){
   if(!Number.isFinite(radius*scale)||radius*scale<2**-1022||!(ix+radius>ix&&ix+radius<x&&iy-radius<iy&&iy-radius>-y))throw new IfcStepError('geometry.profile-fillet','Fillet tangents require finite normal radius and separate straight edges');
   const combined=ifcMultiply(frame,profileFrame),worldRadius=circleBasisRadius(radius*scale,[combined[0],combined[1],combined[2]],[combined[4],combined[5],combined[6]]);
   if(worldRadius===undefined)throw new IfcStepError('geometry.precision','Fillet basis is not representable');
   const quarter=ifcCircleSegments(worldRadius,policy)/4,count=2*quarter+8;
   if(!Number.isSafeInteger(count)||count>policy.maxSegments||!Number.isSafeInteger(18*count-12)||18*count-12>maxValues)throw new IfcStepError('geometry.limit','Fillet exceeds original curve or mesh grant');
   yield;append(-ix,-y);yield;append(ix,-y);
   for(let i=0;i<=quarter;i++){yield;const t=Math.PI-Math.PI*i/(2*quarter);append(i===0?ix:i===quarter?ix+radius:ix+radius+radius*Math.cos(t),i===0?iy-radius:i===quarter?iy:iy-radius+radius*Math.sin(t));}
   for(const [px,py] of [[x,iy],[x,y],[-x,y],[-x,iy]]){yield;append(px!,py!);}
   for(let i=0;i<=quarter;i++){yield;const t=Math.PI/2-Math.PI*i/(2*quarter);append(i===0?-ix-radius:i===quarter?-ix:-ix-radius+radius*Math.cos(t),i===0?iy:i===quarter?iy-radius:iy-radius+radius*Math.sin(t));}
  }else for(const [px,py] of outline){yield;append(px!,py!);}
`+s.slice(b);
 s=replace(s,"if((angle||channel)&&(!Number.isFinite(depth*scale)","if((angle||channel||tee)&&(!Number.isFinite(depth*scale)");
 s=replace(s,"if(hollow||angle||channel){const p=pointAt(a)","if(hollow||angle||channel||tee){const p=pointAt(a)");
 return s;
}
export function register(){
 const s=readFileSync(file,"utf8");assert.equal(createHash("sha256").update(s).digest("hex"),preimage);
 const contents=roundedTSource(s);
 plugin({name:"rounded-t-profile",setup(builder){builder.onLoad({filter:/polyline[.]ts$/},({path})=>path===file?{contents,loader:"ts",resolveDir:dirname(path)}:undefined)}});
}
