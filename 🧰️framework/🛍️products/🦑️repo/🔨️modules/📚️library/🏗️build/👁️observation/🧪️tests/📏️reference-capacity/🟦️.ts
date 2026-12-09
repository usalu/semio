/** 📏️ Contract: the value capacity of a reference capture is sized from the owners of the slice (never below the fixed floor), and the verdict of every case of the table equals an independent count of the values of the document (the replacer of `JSON.stringify` visits each value once).
 * @see ../../📥️reuse/🟨️.mjs `inferenceReferenceCapacitiesV1`, `captureInferenceInventoryReferencesV1` */
import {expect,test} from "bun:test";
import table from "./🔣️.json";
import schema from "../../📥️reuse/🧬️schema/🔣️.json";
import {captureInferenceInventoryReferencesV1,inferenceReferenceCapacitiesV1,inferenceReferenceOwnersV1} from "../../📥️reuse/🟨️.mjs";

const policy=schema.definitions.Policy.const;
const countValues=(document:unknown)=>{let count=0;JSON.stringify(document,(_key,value)=>{count++;return value;});return count;};
const build=(owners:number,chunks:number,valuesPerChunk:number)=>({projects:Object.fromEntries(Array.from({length:owners},(_,index)=>["owner-"+index,Object.fromEntries(Array.from({length:chunks},(_,chunk)=>["c"+chunk,Array.from({length:valuesPerChunk},(_,at)=>at)]))]))});

test("every case of the table is refused or held exactly when the independent value count exceeds the capacity of its owners",()=>{
 for(const row of table.cases){
  const document=build(row.owners,row.chunks,row.valuesPerChunk),capacity=Math.max(policy.maximumValues,row.owners*policy.maximumValuesPerOwner),holds=countValues(document)<=capacity;
  expect(inferenceReferenceOwnersV1(document),row.name).toBe(row.owners);
  expect(holds,row.name).toBe(row.verdict==="holds");
  if(row.verdict==="holds")expect(captureInferenceInventoryReferencesV1(document),row.name).toEqual([]);
  else expect(()=>captureInferenceInventoryReferencesV1(document),row.name).toThrow("traversal capacity exceeded");
 }
});

test("the capacities never fall below the floor and grow with the owners, for the record itself and for a document that holds it",()=>{
 expect(inferenceReferenceCapacitiesV1(0)).toEqual({values:policy.maximumValues,textBytes:policy.maximumTextBytes});
 expect(inferenceReferenceCapacitiesV1(1639).values).toBe(1639*policy.maximumValuesPerOwner);
 expect(inferenceReferenceOwnersV1({a:1,b:2,c:3})).toBe(3);
 expect(inferenceReferenceOwnersV1({projects:{a:1,b:2},other:1})).toBe(2);
 expect(inferenceReferenceOwnersV1(null)).toBe(0);
});
