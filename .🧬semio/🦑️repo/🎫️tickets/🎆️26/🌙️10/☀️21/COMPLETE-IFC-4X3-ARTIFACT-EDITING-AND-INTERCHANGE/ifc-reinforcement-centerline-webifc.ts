import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),pkg=resolve(import.meta.dirname,'🗑️generated/web-ifc-proof');
const web=createRequire(resolve(pkg,'package.json'))(resolve(pkg,'web-ifc-api-node.js')),api=new web.IfcAPI();await api.Init();
const bytes=new Uint8Array(await Bun.file(resolve(root,'🧪️fixtures/official/reinforcing-assembly.ifc')).arrayBuffer());assert.equal(createHash('sha256').update(bytes).digest('hex'),'4ae0a9b011cd7b56d811afb49ff6aa469466c577ddb52f7ca2693183fa1c645a');
const model=api.OpenModel(bytes);try{
 const bar=api.GetLine(model,248),shape=api.GetLine(model,bar.Representation.value),rep=api.GetLine(model,shape.Representations[0].value),mapped=api.GetLine(model,rep.Items[0].value),map=api.GetLine(model,mapped.MappingSource.value),target=api.GetLine(model,mapped.MappingTarget.value),loc=api.GetLine(model,target.LocalOrigin.value);
 const solid=api.GetLine(model,206),curve=api.GetLine(model,solid.Directrix.value),list=api.GetLine(model,curve.Points.value);
 assert.equal(mapped.expressID,245);assert.equal(map.expressID,207);assert.equal(map.MappingOrigin.value,208);assert.equal(map.MappedRepresentation.value,209);assert.equal(api.GetLine(model,209).Items[0].value,206);assert.equal(curve.expressID,205);assert.equal(list.expressID,204);assert.equal(curve.Segments.length,13);
 const values=(id:number,key:string)=>api.GetLine(model,id)[key].map((x:any)=>x.value);
 const axis=(id:number)=>{const a=api.GetLine(model,id);assert.equal(a.Location.value,2);assert.equal(a.Axis,null);assert.equal(a.RefDirection,null)};
 assert.deepEqual(values(2,'Coordinates'),[0,0,0]);axis(3);axis(208);axis(251);assert.equal(api.GetLine(model,1).WorldCoordinateSystem.value,3);assert.equal(bar.ObjectPlacement.value,252);assert.equal(api.GetLine(model,252).PlacementRelTo,null);assert.equal(api.GetLine(model,252).RelativePlacement.value,251);
 assert.equal(api.GetLine(model,100).UnitsInContext.value,101);assert.ok(api.GetLine(model,101).Units.some((x:any)=>x.value===102));const unit=api.GetLine(model,102);assert.equal(unit.UnitType.value,'LENGTHUNIT');assert.equal(unit.Prefix.value,'MILLI');assert.equal(unit.Name.value,'METRE');
 assert.equal(target.Scale.value,1);assert.deepEqual(values(target.Axis1.value,'DirectionRatios'),[1,0,0]);assert.deepEqual(values(target.Axis2.value,'DirectionRatios'),[0,1,0]);assert.deepEqual(values(target.Axis3.value,'DirectionRatios'),[0,0,1]);
 const local=list.CoordList.map((p:any)=>p.map((x:any)=>x.value)),offset=loc.Coordinates.map((x:any)=>x.value);
 assert.deepEqual(offset,[0,25,0]);assert.deepEqual(local[0],[-69,0,-122]);assert.deepEqual(local[19],[69,12,-122]);
 const world=[local[0],local[2],local[19]].map((p:number[])=>p.map((v,i)=>(v+offset[i])*.001));
 assert.deepEqual(world,[[-.069,.025,-.122],[-.0549411254969544,.025,-.0450588745030457],[.069,.037,-.122]]);
 console.log(JSON.stringify({version:'0.0.81',product:248,map:207,item:206,curve:205,points:204,localWitnesses:[local[0],local[2],local[19]],mappedTranslationMm:offset,worldMetres:world,segments:curve.Segments.length}));
}finally{api.CloseModel(model);api.Dispose()}
