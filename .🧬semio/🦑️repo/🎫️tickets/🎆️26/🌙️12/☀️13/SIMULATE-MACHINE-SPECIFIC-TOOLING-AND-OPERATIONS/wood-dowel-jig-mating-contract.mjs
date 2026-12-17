import {readFile} from 'node:fs/promises';
export const row=JSON.parse(await readFile(import.meta.dir+'/wood-dowel-jig-mating.json','utf8'));
export const settings={dowelRadius:row.dowel.radius,dowelLength:row.dowel.length,...Object.fromEntries(Object.entries(row.machine).filter(([,v])=>!Array.isArray(v)))};
export const tool=Object.keys(settings),arrays={datumA:3,datumB:3,assemblyOffset:3,bodyAMin:3,bodyAMax:3,bodyBMin:3,bodyBMax:3,fenceAMin:3,fenceAMax:3,fenceBMin:3,fenceBMax:3};
export const booleans=new Set(['dowelFluted',...Object.keys(row.witness)]),strings=new Set(['secondInput']);
export const authored=['secondInput','datumA','datumB','assemblyOffset',...['bodyA','bodyB','fenceA','fenceB'].flatMap(x=>[x+'Min',x+'Max']),...booleans],signed=new Set(Object.keys(arrays)),fields=[...tool,...authored];
export const snake=s=>s.replace(/[A-Z]/g,c=>'_'+c.toLowerCase()),paramUnit=()=> 'Length',paramId=k=>k,term=(k,i)=>k+['X','Y','Z'][i];
export const measure={measure:'dowelJigMating',...settings,secondInput:row.members[1].id,datumA:row.datumA,datumB:row.datumB,assemblyOffset:row.assemblyOffset,...Object.fromEntries(['bodyA','bodyB','fenceA','fenceB'].flatMap(k=>[[k+'Min',row.machine[k][0]],[k+'Max',row.machine[k][1]]])),dowelFluted:row.dowel.fluted,...row.witness};
export const recipe={recipe:'dowelJigMating',...Object.fromEntries(tool.map(k=>[k,k]))};
