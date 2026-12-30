import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const sourceFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/polyline.ts');
export const preimage='6aed8d3c52722c8d5fcc0a735db9b3a4b1ca4be923099fc3d608dbeb2ae2d8d3';
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('L-profile anchor: '+a.slice(0,90));return input.replace(a,b);}
export function lProfileSource(input:string){
 input=replace(input,"hollow=profile.name==='IFCRECTANGLEHOLLOWPROFILEDEF';","hollow=profile.name==='IFCRECTANGLEHOLLOWPROFILEDEF',angle=profile.name==='IFCLSHAPEPROFILEDEF';");
 input=replace(input,"(!hollow&&((!voids", "(!hollow&&!angle&&((!voids");
 input=replace(input," }else for(let ordinal=0;ordinal<=inner.length;ordinal++){",` }else if(angle){
  ifcGeometryEntity(profile,['IFCLSHAPEPROFILEDEF']);
  const field=(owner:string,name:string)=>ifcGeometryFieldSteps(graph,profile,owner,name),position=yield* field('IFCPARAMETERIZEDPROFILEDEF','Position');let profileFrame=ifcIdentity();if(position.kind!=='unset'){if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')throw new IfcStepError('geometry.placement','Profile placement must be two-dimensional');profileFrame=graph.axis(position);}
  const depth=ifcNumber(yield* field('IFCLSHAPEPROFILEDEF','Depth')),widthValue=yield* field('IFCLSHAPEPROFILEDEF','Width'),width=widthValue.kind==='unset'?depth:ifcNumber(widthValue),thickness=ifcNumber(yield* field('IFCLSHAPEPROFILEDEF','Thickness'));
  for(const name of ['FilletRadius','EdgeRadius','LegSlope']){const value=yield* field('IFCLSHAPEPROFILEDEF',name);if(value.kind!=='unset'&&ifcNumber(value)!==0)throw new IfcStepError('geometry.profile-fillet','Nonzero L-profile fillets or leg slope are not supported');}
  if(!(scale>0)||!Number.isFinite(scale)||![width,depth,thickness].every(v=>v>0&&Number.isFinite(v*scale)&&v*scale>=2**-1022)||!(thickness<width)||!(thickness<depth))throw new IfcStepError('geometry.profile','Positive finite normal dimensions and thinner legs are required');
  const x=width/2,y=depth/2,ix=-x+thickness,iy=-y+thickness;if(!(ix>-x&&ix<x&&iy>-y&&iy<y))throw new IfcStepError('geometry.precision','L-profile legs are not representable');
  const ring:number[]=[];for(const [px,py] of [[-x,-y],[x,-y],[x,iy],[ix,iy],[ix,y],[-x,y]]){yield;const point=ifcTransform(profileFrame,[px!,py!,0]);if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','L-profile coordinates exceed finite range');ring.push(points.length);points.push(point);}rings.push(ring);
 }else for(let ordinal=0;ordinal<=inner.length;ordinal++){`);
 input=replace(input," if(!Number.isSafeInteger(18*points.length+12*(rings.length-1)-12)"," if(angle&&(!Number.isFinite(depth*scale)||depth*scale<2**-1022||Math.abs(depth*vector[2]*scale)<2**-1022))throw new IfcStepError('geometry.precision','L-profile depth and transverse height require normal binary64 SI measures');\n if(!Number.isSafeInteger(18*points.length+12*(rings.length-1)-12)");
 input=replace(input,"if(hollow){const p=pointAt(a)","if(hollow||angle){const p=pointAt(a)");
 input=replace(input,'Hollow rectangle vertices collapse at represented precision','Profile vertices collapse at represented precision');
 input=replace(input,'Hollow rectangle triangles collapse at represented precision','Profile triangles collapse at represented precision');
 return input;
}
export function register(){const source=readFileSync(sourceFile,'utf8');if(createHash('sha256').update(source).digest('hex')!==preimage)throw Error('L-profile preimage changed');const contents=lProfileSource(source);plugin({name:'l-profile',setup(build){const filter=new RegExp('^'+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(sourceFile)}));}});}
