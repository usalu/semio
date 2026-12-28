/** 🧾️ Shared receipt vectors agree with an independent JSON Schema validator. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";
import {requireSnapshotFlowReceiptV1} from "../🟦️.ts";
test("Flow receipt schema admits only exact generation vectors",()=>{const ajv=new Ajv({strict:false});const valid=ajv.compile({...schema.definitions.FlowReceipt,definitions:schema.definitions});for(const row of cases){expect(valid(row.value)).toBe(row.valid);expect(validateJsonSchemaSubset(schema.definitions.FlowReceipt,row.value,schema).length===0).toBe(row.valid);}});
test("fabricated Flow receipt cannot claim a source scope",async()=>{await expect(requireSnapshotFlowReceiptV1({} as any,{} as any,{} as any,cases[0]!.value.binding,{device:"1",inode:"2"})).rejects.toThrow();});
