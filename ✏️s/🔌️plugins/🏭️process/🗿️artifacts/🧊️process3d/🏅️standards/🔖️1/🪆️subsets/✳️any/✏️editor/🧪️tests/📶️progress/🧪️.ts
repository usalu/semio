/** ⚖️ Independent fixture validation for scoped Process progress controls. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
test("Process progress cases name exact scopes, locale and cancellation identity",()=>{
 const schema={type:"object",required:["operationId","generation","completed","surfaces","cases"],properties:{operationId:{type:"string",pattern:"^[0-9a-f]{16}$"},generation:{type:"string",pattern:"^[0-9a-f]{16}$"},completed:{type:"integer",minimum:0},surfaces:{type:"array",minItems:2,maxItems:2,items:{type:"object",required:["role","body","controller"]}},cases:{type:"array",minItems:2,maxItems:2,items:{type:"object",required:["locale","cancelling","caption","cancel","label"]}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 expect(fixture.surfaces.map(x=>[x.role,x.body,x.controller])).toEqual([["viewer","process.view.main","s.process.process3d@1/*#viewer"],["editor","process.play.main","s.process.process3d@1/*#editor"]]);
 expect(fixture.cases.map(x=>[x.locale,x.cancelling,x.caption,x.cancel,x.label])).toEqual([["en",false,`Working · Completed units: ${fixture.completed}`,"Cancel","Copy"],["de",true,`Wird abgebrochen · Abgeschlossene Schritte: ${fixture.completed}`,"Abbrechen","Kopieren"]]);
});
