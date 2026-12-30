import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
import {text} from './ifc-logical-fixture.ts';
import {register} from './ifc-logical-overlay.ts';
register();
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),{parseIfc4x3Step,writeIfc4x3Step}=await import(root+'/🚪️io/step.ts'),{IfcEditHistory}=await import(root+'/🧬️schema/🧬️mutations/🟦️.ts'),{inspectScalarProperties,editPropertyScalar}=await import(root+'/🧪️prototype/properties.ts');
const pkg=resolve(import.meta.dirname,'🗑️generated/web-ifc-proof');assert.equal((await Bun.file(resolve(pkg,'package.json')).json()).version,'0.0.81');const web=createRequire(resolve(pkg,'package.json'))(resolve(pkg,'web-ifc-api-node.js')),api=new web.IfcAPI();await api.Init();
try{const snapshot=await parseIfc4x3Step(text),row=(await inspectScalarProperties(snapshot,16n,{}))[0]!,history=await IfcEditHistory.create(snapshot);for(const value of ['T','F','U']){const scalar=editPropertyScalar(row,value,'en');await history.executeAsync({mutation:'setEntityValue',id:row.id,index:row.index,path:[],value:{kind:'typedValue',value:{name:row.type,items:[scalar]}}},history.revision);const model=api.OpenModel(new TextEncoder().encode(await writeIfc4x3Step(history.snapshot)));try{assert.equal(api.GetModelSchema(model),'IFC4X3_ADD2');const raw=api.GetRawLineData(model,17).arguments[2];assert.equal(raw.typecode,web.IFCLOGICAL);assert.equal(raw.value,value==='U'?undefined:value==='T');console.log(JSON.stringify({value,typecode:raw.typecode,webIfcValue:raw.value??null}));}finally{api.CloseModel(model);}}}finally{api.Dispose();}
