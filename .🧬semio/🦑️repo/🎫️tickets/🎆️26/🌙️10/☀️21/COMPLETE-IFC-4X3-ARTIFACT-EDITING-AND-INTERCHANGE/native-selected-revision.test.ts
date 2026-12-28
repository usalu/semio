import {test,expect} from 'bun:test';
import _ from 'lodash';
import {readFileSync} from 'node:fs';
import {editSemantic} from "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/🔎️semantics/🟦️.ts";
import {ifc2x3SelectionPath} from "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🔎️inspector/🟦️.ts";
const {cases}=JSON.parse(readFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/native-selected-revision-cases.json",'utf8'));
test('selected IDs survive reorder but do not attest the displayed revision',()=>{
 for(const row of cases){
  const id=BigInt(row.id);
  const ifc4={entities:row.rows.map((entity:any)=>({id:BigInt(entity.id),name:'IFCWALL',args:[{kind:'unset'},{kind:'unset'},{kind:'string',value:entity.name}]}))};
  const ifc2={document:{instances:row.rows.map((entity:any)=>({id:BigInt(entity.id),entities:[['IFCWALL',[]]]}))}};
  const oracle=_.findIndex(row.rows,(entity:any)=>entity.id===row.id);
  expect(oracle<0?null:oracle).toBe(row.expectedRow);
  expect(row.displayedRevision===row.currentRevision).toBe(row.fenceAdmits);
  if(oracle<0){expect(()=>editSemantic(ifc4 as any,id,'name',row.proposed)).toThrow();expect(()=>ifc2x3SelectionPath(ifc2 as any,'ifc-'+row.id,'/entities/0/arguments/2/value')).toThrow();continue;}
  const mutation=editSemantic(ifc4 as any,id,'name',row.proposed);
  expect(mutation.id).toBe(id);expect(mutation.index).toBe(2);expect(mutation.value).toEqual({kind:'string',value:row.proposed});
  expect(ifc2x3SelectionPath(ifc2 as any,'ifc-'+row.id,'/entities/0/arguments/2/value')).toBe('/document/instances/'+oracle+'/entities/0/arguments/2/value');
  if(row.name==='stale-same-target')expect(row.rows[oracle].name).not.toBe(row.displayedName);
  if(row.name==='different-full-revision-same-prefix')expect(row.displayedRevision.slice(0,16)).toBe(row.currentRevision.slice(0,16));
 }
});
