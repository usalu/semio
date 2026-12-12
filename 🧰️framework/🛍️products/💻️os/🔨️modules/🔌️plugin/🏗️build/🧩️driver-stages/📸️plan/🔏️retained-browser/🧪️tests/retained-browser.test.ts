import {expect,test} from 'bun:test';
import {requireRetainedBrowserSourceV1} from '../🟦️.ts';
import {readFileSync} from 'node:fs';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv';
import vectors from './browser-retained-authority-vectors.json' with {type:'json'};
import schema from './browser-retained-authority-vectors.schema.json' with {type:'json'};

test('retained authority rejects forgery, lost custody and unselected plans',async()=>{
 expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true);
 const source=readFileSync(new URL('../🟦️.ts',import.meta.url),'utf8'),code=new Bun.Transpiler({loader:'ts'}).transformSync(source.slice(source.indexOf('declare const retainedBrowserSourceBrand'))).replaceAll('export function','function').replaceAll('export async function','async function');
 const db=new Database(':memory:');
 try{for(const row of vectors){const invocation={capabilities:{}},other={capabilities:{}},control={},cut={sourceRoot:'/held',sourceDigest:'a'.repeat(64)},overlay={},events:string[]=[];let alive=true,token:any;
  const ports={requireRetainedPlaygroundPreparationOverlayV1:(_inv:unknown,_cut:unknown,_overlay:unknown,_control:unknown)=>{if(!alive||row.mutation==='overlay'||row.mutation==='cancelled')throw Error('custody');return {workspace:row.mutation==='workspace'?'/other':'/workspace',sourceRoot:'/held',sourceDigest:row.mutation==='cut'?'b'.repeat(64):'a'.repeat(64)};},recheckRetainedPlaygroundPreparationOverlayV1:async()=>{events.push('recheck');},readNativeCallerAuthorityV1:()=>({original:{buildMode:row.mutation==='profile'?'release':'prototype'}}),sameCallerCheckoutV1:()=>true,componentSnapshotPlanV1:(_w:string,_r:string,ids:Set<string>,mode:string)=>{expect(mode).toBe('prototype');events.push('plan');return {ids:[...ids]};}};
  const api=new Function(...Object.keys(ports),code+';return {withRetainedBrowserSourceV1,requireRetainedBrowserSourceV1,requireRetainedBrowserSourcePlanV1};')(...Object.values(ports));let allowed=true;
  try{await api.withRetainedBrowserSourceV1('/workspace',invocation,control,cut,overlay,row.mutation==='empty'?[]:row.mutation==='duplicate'?['bim','bim']:['bim'],async(value:any)=>{token=value;api.requireRetainedBrowserSourcePlanV1(value,row.mutation==='caller'?other:invocation,control,new Set(row.mutation==='plugin'?['office']:row.mutation==='multiple'?['bim','office']:['bim']));});}catch{allowed=false;}
  expect(allowed,row.name).toBe(row.allowed);expect(allowed,row.name).toBe(Boolean((db.query('select ?1 = ?2').get(row.mutation,'none') as any)['?1 = ?2']));
  if(token)expect(()=>api.requireRetainedBrowserSourceV1(token,invocation,control)).toThrow();expect(()=>api.requireRetainedBrowserSourceV1({},invocation,control)).toThrow();expect(events.filter(e=>e==='plan').length,row.name).toBe(Number(row.allowed));
 }}finally{db.close();}
});

test('retained authority rejects an unissued capability through its production module',()=>{expect(()=>requireRetainedBrowserSourceV1({} as never,{} as never,{} as never)).toThrow();});
