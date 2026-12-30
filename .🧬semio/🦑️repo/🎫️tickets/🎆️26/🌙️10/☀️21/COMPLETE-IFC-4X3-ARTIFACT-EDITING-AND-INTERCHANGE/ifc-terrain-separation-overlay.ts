/** 📐 Probes exact shared-vertex separation before uncertain epsilon overlap. */
import {readFileSync} from 'node:fs';import {createHash} from 'node:crypto';import {resolve} from 'node:path';import {root} from './ifc-straight-sectioned-solid-fixture.ts';
export const file=resolve(root,'🚪️io/geometry/../../../../../../📐️geometry/🧊️boolean/🟦️.ts');
export function source(input:string){const needle='if(ad.every(v=>v>EPS)||ad.every(v=>v< -EPS)||bd.every(v=>v>EPS)||bd.every(v=>v< -EPS))continue;';if(input.split(needle).length!==2)throw Error('separation anchor');const helper=readFileSync(resolve(import.meta.dirname,'ifc-terrain-shared-vertex.ts'),'utf8').replace('export function exactSharedVertexSeparation','function exactSharedVertexSeparation');return input.replace(needle,needle+'\n  if(common.length===1){const other=b.p.filter((_,k)=>b.ids[k]!==common[0]),distance=ad.filter((_,k)=>b.ids[k]!==common[0]);if(other.length===2&&(distance.every(v=>v>0)||distance.every(v=>v<0))&&Math.min(...distance.map(Math.abs))<32*EPS&&exactSharedVertexSeparation(a.p,other))continue;}')+'\n'+helper;}
export const preimage='2f4210cbf825125168a59ebcbfc8c5a4b393f333b8d12304b6b12527dc263251';
export function update(){const input=readFileSync(file,'utf8');if(createHash('sha256').update(input).digest('hex')!==preimage)throw Error('boolean source changed');return source(input);}
export function terrainSeparationUpdates(){return new Map([[file,update()]]);}
export const candidate=update();
