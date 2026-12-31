/** 🧪 Verifies source-owned shared cap trims with independent vector witnesses. */
import {expect,test} from 'bun:test';
import Ajv from 'ajv';
import cases from './ifc-top-shared-trim-cases.json';
import schema from './ifc-top-shared-trim-cases.schema.json';
import {Vector3} from 'three';
import {readSharedTopTrim} from './ifc-top-shared-trim.ts';
const file='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc';
test('original top edges are shared exact source boundaries',async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=await Bun.file(file).text(), result=await readSharedTopTrim(source,{});
 expect(result.map(x=>[x.face,x.surface,x.edge,x.curve])).toEqual([[131,122,65,64],[147,138,77,76],[163,154,73,72],[179,170,69,68]]);
 for(const edge of result){
  expect(edge.capDirection).toBe(1); expect(edge.sideDirection).toBe(-1);
  const a=new Vector3(...edge.start),b=new Vector3(...edge.end);
  for(let i=0;i<=32;i++){
   const t=i/32,p=edge.sample(t),q=a.clone().lerp(b,t);
   expect(new Vector3(...p).distanceTo(q)).toBeLessThan(1e-14);
  }
  expect(()=>edge.sample(-0.1)).toThrow(); expect(()=>edge.sample(NaN)).toThrow();
 }
 const point=(id:number)=>{const m=new RegExp('(?:^|\\n)#'+id+'= IFCCARTESIANPOINT\\(\\(([^()]+)\\)\\);').exec(source);if(!m)throw Error('missing source point');return m[1]!.split(',').map(n=>{const [a,b='']=n.split('.');return BigInt(a!)*10n**15n+BigInt((a!.startsWith('-')?'-':'')+(b+'0'.repeat(15)).slice(0,15));});};
 const a=point(123),b=point(125),d=point(129);
 expect((b[0]!-a[0]!)*(d[2]!-a[2]!)-(b[2]!-a[2]!)*(d[0]!-a[0]!)).not.toBe(0n);
 await expect(readSharedTopTrim(source.replace('0.183012701892219','0.183012701892218'),{})).rejects.toThrow('trim.source-digest');
 await expect(readSharedTopTrim(source,{maxBytes:1})).rejects.toThrow('trim.source-limit');
 const during=new AbortController(); let progress=0;
 await expect(readSharedTopTrim(source,{signal:during.signal,progress:n=>{progress=n;during.abort();}})).rejects.toThrow(); expect(progress).toBe(1);
 const controller=new AbortController(); controller.abort();
 await expect(readSharedTopTrim(source,{signal:controller.signal})).rejects.toThrow();
});
