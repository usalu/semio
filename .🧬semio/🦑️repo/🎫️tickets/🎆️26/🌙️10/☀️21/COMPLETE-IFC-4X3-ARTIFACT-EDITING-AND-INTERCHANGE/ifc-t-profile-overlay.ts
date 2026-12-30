import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { dirname,resolve } from "node:path";
import { readFileSync } from "node:fs";
import { plugin } from "bun";

export const tGeometryFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/polyline.ts");
export const tGeometryPreimage="b1c617b25ee63ba3184a238b3d907f4f2e436d2c56fda48ddb19b0edc5163384";

function update(source:string,old:string,next:string) {
  assert.equal(source.split(old).length,2,old);
  return source.replace(old,()=>next);
}

/** 🏗️ Adds the square-corner T-section alongside the existing U-section extrusion. */
export function tProfileSource(source:string) {
  source=update(source,"channel=profile.name==='IFCUSHAPEPROFILEDEF';","channel=profile.name==='IFCUSHAPEPROFILEDEF',tee=profile.name==='IFCTSHAPEPROFILEDEF';");
  source=update(source,"!hollow&&!angle&&!channel&&","!hollow&&!angle&&!channel&&!tee&&");
  const a=source.indexOf(" }else if(channel){"),b=source.indexOf(" }else for(let ordinal=0",a);
  assert.ok(a>=0&&b>a);
  return source.slice(0,a)+` }else if(channel||tee){
  const profileName=channel?'IFCUSHAPEPROFILEDEF':'IFCTSHAPEPROFILEDEF';
  ifcGeometryEntity(profile,[profileName]);
  const field=(owner:string,name:string)=>ifcGeometryFieldSteps(graph,profile,owner,name);
  const position=yield* field('IFCPARAMETERIZEDPROFILEDEF','Position');let profileFrame=ifcIdentity();
  if(position.kind!=='unset'){if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')throw new IfcStepError('geometry.placement','Profile placement must be two-dimensional');profileFrame=graph.axis(position);}
  const depth=ifcNumber(yield* field(profileName,'Depth')),width=ifcNumber(yield* field(profileName,'FlangeWidth')),web=ifcNumber(yield* field(profileName,'WebThickness')),flange=ifcNumber(yield* field(profileName,'FlangeThickness'));
  const unsupported=channel?['FilletRadius','EdgeRadius','FlangeSlope']:['FilletRadius','FlangeEdgeRadius','WebEdgeRadius','WebSlope','FlangeSlope'];
  for(const name of unsupported){const value=yield* field(profileName,name);if(value.kind!=='unset'&&ifcNumber(value)!==0)throw new IfcStepError('geometry.profile-fillet','Nonzero fillets or slopes are not supported for this profile');}
  const flangeLimit=channel?depth/2:depth;
  if(!(scale>0)||!Number.isFinite(scale)||![width,depth,web,flange].every(v=>v>0&&Number.isFinite(v*scale)&&v*scale>=2**-1022)||!(web<width)||!(flange<flangeLimit))throw new IfcStepError('geometry.profile','Positive finite normal dimensions and thinner section walls are required');
  const x=width/2,y=depth/2,ix=channel?-x+web:web/2,iy=y-flange;
  if(!(ix>(channel?-x:0)&&ix<x&&iy>(channel?0:-y)&&iy<y))throw new IfcStepError('geometry.precision','Profile walls are not representable');
  const outline=channel
   ? [[-x,-y],[x,-y],[x,-iy],[ix,-iy],[ix,iy],[x,iy],[x,y],[-x,y]]
   : [[-ix,-y],[ix,-y],[ix,iy],[x,iy],[x,y],[-x,y],[-x,iy],[-ix,iy]];
  const ring:number[]=[];
  for(const [px,py] of outline){yield;const point=ifcTransform(profileFrame,[px!,py!,0]);if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','Profile coordinates exceed finite range');ring.push(points.length);points.push(point);}
  rings.push(ring);
`+source.slice(b);
}

export function register(){
  const source=readFileSync(tGeometryFile,"utf8");
  assert.equal(createHash("sha256").update(source).digest("hex"),tGeometryPreimage);
  const contents=tProfileSource(source);
  plugin({name:"t-profile",setup(builder){
    builder.onLoad({filter:/polyline[.]ts$/},({path})=>path===tGeometryFile?{contents,loader:"ts",resolveDir:dirname(path)}:undefined);
  }});
}
