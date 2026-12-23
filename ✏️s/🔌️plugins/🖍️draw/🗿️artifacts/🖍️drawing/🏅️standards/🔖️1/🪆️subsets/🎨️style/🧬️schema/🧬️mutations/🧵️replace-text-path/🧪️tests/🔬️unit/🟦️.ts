/** 🧵️ Shared text path mutation contract checked against Immer and Ajv. */
import {expect,test} from "bun:test";
import {produce} from "immer";
import {semioSchemaAjvV1} from "@semio-tech/framework/schema/oracles/validator";
import {applyTextPathEdit,type ReplaceTextPath} from "../../🦠️mutation/🟦️.ts";
import {inverse} from "../../↩️inverse/🟦️.ts";
import documentSchema from "../../../../../../✳️any/🧬️schema/🔣️.json";
import before from "../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/📸️snapshot/⬅️before/🔣️.json";
import after from "../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/📸️snapshot/➡️after/🔣️.json";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/🦠️mutation/🔣️.json";
test("text path binding is an atomic reversible swap",()=>{
  const edit=fixture as unknown as ReplaceTextPath;
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(documentSchema).compile({$ref:`${documentSchema.$id}#/$defs/DrawingTextPath`});
  expect(validate(edit.path)).toBe(true);
  for(const invalid of [{layerId:"",startOffset:0,side:"left"},{layerId:"shape-a",startOffset:0,side:"top"},{layerId:"shape-a",side:"left"}]){expect(validate(invalid)).toBe(false);expect(()=>applyTextPathEdit(before,{layerId:"text-a",path:invalid as never})).toThrow();}
  const result=applyTextPathEdit(before,edit);
  expect(result).toEqual(after as never);
  expect(result).toEqual(produce(before,draft=>{Object.assign(draft.layers[1]!,{path:edit.path});}));
  expect(applyTextPathEdit(result,inverse(edit,undefined)[0]!)).toEqual(before);
  expect(()=>applyTextPathEdit(before,{...edit,layerId:"shape-a"})).toThrow();
  expect(()=>applyTextPathEdit(before,{layerId:"text-a",path:{...edit.path!,layerId:"text-a"}})).toThrow();
});
