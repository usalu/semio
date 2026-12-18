import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json" with {type:"json"};
import {parseWindowSelectionReceiptV1} from "../🟦️.ts";
const row={version:1,kind:"window-transient-text-selection",activationGeneration:"42",actionSequence:"7",operationId:"17",operationGeneration:"9",instanceId:1,documentGeneration:"6",windowId:"writer-2",windowKindId:"writer",generationBefore:"19",generationAfter:"20",selection:{start:"3",end:"9",splice:"7"}};
test("selection page shape and semantic transition",()=>{const check=new Ajv({strict:false}).compile(schema);for(const valid of [row,{...row,instanceId:0},{...row,selection:null}]){expect(check(valid)).toBe(true);expect(parseWindowSelectionReceiptV1(valid)).toEqual(valid)}for(const invalid of [{...row,extra:true},{...row,instanceId:-1},{...row,actionSequence:"0"},{...row,operationId:"18446744073709551616"},{...row,selection:{start:"3",end:"9"}}]){expect(check(invalid)).toBe(false);expect(()=>parseWindowSelectionReceiptV1(invalid)).toThrow()}expect(check({...row,generationAfter:"21"})).toBe(true);expect(()=>parseWindowSelectionReceiptV1({...row,generationAfter:"21"})).toThrow();});
