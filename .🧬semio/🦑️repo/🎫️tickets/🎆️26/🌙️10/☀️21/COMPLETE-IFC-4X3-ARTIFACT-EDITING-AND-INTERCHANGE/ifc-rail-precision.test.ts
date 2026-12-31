/** 🧪 Checks the pinned rail certificate and independent floating spline samples. */
import {expect,test} from 'bun:test';
import Ajv from 'ajv';
import schema from './ifc-rail-precision-cases.schema.json';
import {Vector3,Vector4} from 'three';
import {NURBSCurve} from 'three/addons/curves/NURBSCurve.js';
import cases from './ifc-rail-precision-cases.json';
import {certifyOriginalRail} from './ifc-rail-precision.ts';
const file='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc';
test('original rail admits a rigorous bound below authored precision',async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const source=await Bun.file(file).text(),c=await certifyOriginalRail(source,{});
 expect(c.sourceDigest).toBe(cases.sourceSha256); expect(c.unit).toBe('METRE');
 expect([c.upperNumerator,c.upperDenominator,c.lowerNumerator,c.lowerDenominator]).toEqual([20n,30000000000000000n,4109422863405994200n,35827687752661209600000000000000000n]);
 expect(c.lowerNumerator>0n).toBe(true); expect(c.upperNumerator*100000n<c.upperDenominator).toBe(true);
 expect(c.lowerNumerator*c.upperDenominator<=c.upperNumerator*c.lowerDenominator).toBe(true);
 const points=c.controls.map(p=>new Vector4(...p,1));
 const spline=new NURBSCurve(3,[0,0,0,0,1,1,1,1],points);
 for(let i=0;i<=16;i++){const t=i/16,actual=spline.getPoint(t),line=new Vector3(...c.controls[0]!).lerp(new Vector3(...c.controls[3]!),t);expect(actual.distanceTo(line)).toBeLessThan(2e-15);}
 await expect(certifyOriginalRail(source.replace('0.00001','0.00002'),{})).rejects.toThrow('rail.source-digest');
 await expect(certifyOriginalRail(source,{maxBytes:1})).rejects.toThrow('rail.source-limit');
 const during=new AbortController();let progress=0;await expect(certifyOriginalRail(source,{signal:during.signal,progress:n=>{progress=n;during.abort();}})).rejects.toThrow();expect(progress).toBe(1);
 const controller=new AbortController();controller.abort();await expect(certifyOriginalRail(source,{signal:controller.signal})).rejects.toThrow();
});
