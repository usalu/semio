import {test,expect} from "bun:test";
import {parseDrawingLayerPatch} from "../../../../../✳️any/🧬️schema/🔺️diff/🟦️.ts";
import cases from "./🔣️.json";
import {applyBooleanOperands,inverseBooleanOperands} from "../🦠️mutation/🟦️.ts";
for(const row of cases)test(row.name,()=>{
 const doc={layers:row.layers};
 if(!row.valid){expect(()=>applyBooleanOperands(doc as any,row.mutation)).toThrow();return;}
 const inverse=inverseBooleanOperands(doc as any,row.mutation);
 const after=applyBooleanOperands(doc as any,row.mutation);
 expect(applyBooleanOperands(after,inverse)).toEqual(doc);
 expect(applyBooleanOperands(doc as any,row.mutation)).toEqual(after);
});

test("sparse diff retains operand order and empty replacement",()=>{
 expect(parseDrawingLayerPatch({booleanOperands:["q","p"]}).booleanOperands).toEqual(["q","p"]);
 expect(parseDrawingLayerPatch({booleanOperands:[]}).booleanOperands).toEqual([]);
 expect(()=>parseDrawingLayerPatch({booleanOperands:[4]})).toThrow();
});
