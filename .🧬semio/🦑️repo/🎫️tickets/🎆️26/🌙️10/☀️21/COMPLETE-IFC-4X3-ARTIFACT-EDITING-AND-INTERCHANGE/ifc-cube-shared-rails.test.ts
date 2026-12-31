/** 🧪 Independently samples all cubic boundaries and checks both candidate lower lifts. */
import {expect,test} from 'bun:test';
import Decimal from 'decimal.js';
import Ajv from 'ajv';
import schema from './ifc-cube-shared-rails.schema.json';
import cases from './ifc-cube-shared-rails.json';
import {inspectCubeSharedRails} from './ifc-cube-shared-rails.ts';
const file='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc';
test('all side rails agree across patches while the lower plane lift misses vertices',async()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);const source=await Bun.file(file).text(),proof=await inspectCubeSharedRails(source);expect(proof.status).toBe(cases.status);await expect(inspectCubeSharedRails(source+' ')).rejects.toThrow('rails.source-digest');const abort=new AbortController();abort.abort();await expect(inspectCubeSharedRails(source,abort.signal)).rejects.toThrow();
 Decimal.set({precision:60});const point=(id:number)=>new RegExp('(?:^|\\n)#'+id+'= IFCCARTESIANPOINT\\(\\(([^()]+)\\)\\);').exec(source)![1]!.split(',').map(x=>new Decimal(x));
 for(const [i,c] of cases.rails.entries()){
  const result=proof.rails[i]!;expect(result.edge).toBe(c.edge);expect(result.e).toEqual(c.e);expect(result.f).toEqual(c.f);const a=c.left.map(point),b=c.right.map(point);
  for(let n=0;n<=40;n++){const t=new Decimal(n).div(40),u=new Decimal(1).minus(t);for(let k=0;k<3;k++){const evalC=(p:Decimal[][])=>p[0]![k]!.mul(u.pow(3)).plus(p[1]![k]!.mul(3).mul(u.pow(2)).mul(t)).plus(p[2]![k]!.mul(3).mul(u).mul(t.pow(2))).plus(p[3]![k]!.mul(t.pow(3)));const line=a[0]![k]!.mul(u).plus(a[3]![k]!.mul(t)),v=evalC(a);expect(v.eq(evalC(b))).toBe(true);expect(v.minus(line).abs().lte(new Decimal(result.bound[k]!).div(cases.denominator))).toBe(true)}}
 }
 for(const c of proof.lower)for(const m of c.mismatches){expect(m.worldMatches).toBe(true);expect(m.planeMatches).toBe(false)}
});
