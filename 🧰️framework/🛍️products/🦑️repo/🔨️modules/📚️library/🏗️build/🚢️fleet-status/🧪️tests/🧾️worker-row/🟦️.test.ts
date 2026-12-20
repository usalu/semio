import {expect,test} from "bun:test";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import fleet from "../../🧬️schema/🔣️.json" with {type:"json"};
import message from "./🔣️.json" with {type:"json"};

test("a native worker row with its record stamp is a valid read message",()=>{
 expect(validateJsonSchemaSubset(fleet.definitions.WorkerReadMessage,message,fleet)).toEqual([]);
 expect(validateJsonSchemaSubset(fleet.definitions.WorkerReadMessage,{...message,row:{...message.row,recordUpdatedMs:0}},fleet).length).toBeGreaterThan(0);
});
