import {test, expect} from "bun:test";
import Ajv from "ajv";
import {ANY} from "./acceptance/model.ts";
const root=ANY+"/🧬️schema/🧬️mutations/🪟️fenestration/";
test("atomic capture retains full source rank and ordered authored ring",async()=>{
 const schema=await Bun.file(root+"♻️restore/🧬️schema/🔣️.json").json();
 const fixture=await Bun.file(root+"🚪️delete/🧪️native/🧫️fixtures/🔣️.json").json();
 const steps=fixture.cases[0].inverseSteps;const value={create:steps[1].Create,verticesM:steps[0].Vertices.newVerticesM};
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(value)).toBe(true);expect(value.create.index).toBe(0);expect(value.verticesM).toEqual(fixture.existingRows[0].vertices_m);
 expect(validate({...value,create:{...value.create,index:null}})).toBe(false);
 expect(validate({...value,verticesM:[[0,0,0],[1,0,0]]})).toBe(false);
});
