import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const sourceFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/polyline.ts');
export const preimage='6bd5cb40aa44fb2280f33443e4dc0ee257346e7607800e5cba0eaecea7660fa1';
function replace(input:string,a:string,b:string){if(input.split(a).length!==2)throw Error('U-profile anchor: '+a.slice(0,100));return input.replace(a,b);}
export function uProfileSource(input:string){
 input=replace(input,"angle=profile.name==='IFCLSHAPEPROFILEDEF';","angle=profile.name==='IFCLSHAPEPROFILEDEF',channel=profile.name==='IFCUSHAPEPROFILEDEF';");
 input=replace(input,'(!hollow&&!angle&&((!voids','(!hollow&&!angle&&!channel&&((!voids');
 input=replace(input," }else for(let ordinal=0;ordinal<=inner.length;ordinal++){",` }else if(channel){
  ifcGeometryEntity(profile,['IFCUSHAPEPROFILEDEF']);
  const field=(owner:string,name:string)=>ifcGeometryFieldSteps(graph,profile,owner,name),position=yield* field('IFCPARAMETERIZEDPROFILEDEF','Position');let profileFrame=ifcIdentity();if(position.kind!=='unset'){if(graph.ref(position).name!=='IFCAXIS2PLACEMENT2D')throw new IfcStepError('geometry.placement','Profile placement must be two-dimensional');profileFrame=graph.axis(position);}
  const depth=ifcNumber(yield* field('IFCUSHAPEPROFILEDEF','Depth')),width=ifcNumber(yield* field('IFCUSHAPEPROFILEDEF','FlangeWidth')),web=ifcNumber(yield* field('IFCUSHAPEPROFILEDEF','WebThickness')),flange=ifcNumber(yield* field('IFCUSHAPEPROFILEDEF','FlangeThickness'));
  for(const name of ['FilletRadius','EdgeRadius','FlangeSlope']){const value=yield* field('IFCUSHAPEPROFILEDEF',name);if(value.kind!=='unset'&&ifcNumber(value)!==0)throw new IfcStepError('geometry.profile-fillet','Nonzero U-profile fillets or flange slope are not supported');}
  if(!(scale>0)||!Number.isFinite(scale)||![width,depth,web,flange].every(v=>v>0&&Number.isFinite(v*scale)&&v*scale>=2**-1022)||!(web<width)||!(flange<depth/2))throw new IfcStepError('geometry.profile','Positive finite normal dimensions and thinner channel walls are required');
  const x=width/2,y=depth/2,ix=-x+web,iy=y-flange;if(!(ix>-x&&ix<x&&iy>0&&iy<y))throw new IfcStepError('geometry.precision','U-profile walls are not representable');
  const ring:number[]=[];for(const [px,py] of [[-x,-y],[x,-y],[x,-iy],[ix,-iy],[ix,iy],[x,iy],[x,y],[-x,y]]){yield;const point=ifcTransform(profileFrame,[px!,py!,0]);if(point.some(v=>!Number.isFinite(v)))throw new IfcStepError('geometry.range','U-profile coordinates exceed finite range');ring.push(points.length);points.push(point);}rings.push(ring);
 }else for(let ordinal=0;ordinal<=inner.length;ordinal++){`);
 input=replace(input,'if(angle&&(!Number.isFinite(depth*scale)','if((angle||channel)&&(!Number.isFinite(depth*scale)');
 input=replace(input,'L-profile depth and transverse height require normal binary64 SI measures','Profile depth and transverse height require normal binary64 SI measures');
 input=replace(input,'if(hollow||angle){const p=pointAt(a)','if(hollow||angle||channel){const p=pointAt(a)');
 return input;
}
export function register(){const source=readFileSync(sourceFile,'utf8');if(createHash('sha256').update(source).digest('hex')!==preimage)throw Error('U-profile preimage changed');const contents=uProfileSource(source);plugin({name:'u-profile',setup(build){const filter=new RegExp('^'+sourceFile.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(sourceFile)}));}});}
