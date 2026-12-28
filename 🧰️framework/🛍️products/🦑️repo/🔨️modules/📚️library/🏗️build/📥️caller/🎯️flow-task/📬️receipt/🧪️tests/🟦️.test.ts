import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";
import {isFlowSiteReceiptRecordV1,withReceivedFlowSiteArtifactGroupV1} from "../🟦️.ts";
test("receipt records match independent schema validation",()=>{const valid=new Ajv({strict:false}).compile(schema);for(const row of cases){expect(valid(row.value)).toBe(row.expected);expect(isFlowSiteReceiptRecordV1(row.value)).toBe(row.expected)}});

test("a fabricated artifact group cannot establish custody",async()=>{await expect(withReceivedFlowSiteArtifactGroupV1({} as any,{} as any,{} as any,{} as any,async()=>{})).rejects.toThrow()});
