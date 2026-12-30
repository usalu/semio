import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
const pkg=resolve(import.meta.dirname,'🗑️generated/web-ifc-proof'),web=createRequire(resolve(pkg,'package.json'))(resolve(pkg,'web-ifc-api-node.js')),api=new web.IfcAPI();
assert.equal((await Bun.file(resolve(pkg,'package.json')).json()).version,'0.0.81');
await api.Init();
const bytes=new Uint8Array(await Bun.file(resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc')).arrayBuffer());
assert.equal(createHash('sha256').update(bytes).digest('hex'),'c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885');
const model=api.OpenModel(bytes);
try {
 const projects=api.GetLineIDsWithType(model,web.IFCPROJECT);assert.equal(projects.size(),1);assert.equal(projects.get(0),13);
 const project=api.GetLine(model,13);assert.equal(project.UnitsInContext.value,14);
 assert.deepEqual(api.GetLine(model,14).Units.map((v:any)=>v.value),[15,16,17]);
 for(const [id,type,prefix,name] of [[15,'LENGTHUNIT','MILLI','METRE'],[16,'AREAUNIT',null,'SQUARE_METRE'],[17,'VOLUMEUNIT',null,'CUBIC_METRE']] as const){
  const u=api.GetLine(model,id);assert.equal(u.type,web.IFCSIUNIT);assert.equal(u.UnitType.value,type);assert.equal(u.Prefix?.value??null,prefix);assert.equal(u.Name.value,name);
 }
 for(const id of [53,54,55])assert.equal(api.GetLine(model,id).Unit,null);
 console.log(JSON.stringify({version:'0.0.81',project:13,assignment:14,units:[[15,'LENGTHUNIT','MILLI','METRE'],[16,'AREAUNIT',null,'SQUARE_METRE'],[17,'VOLUMEUNIT',null,'CUBIC_METRE']],quantities:[53,54,55]}));
}finally{api.CloseModel(model);api.Dispose();}
