import {test,expect} from "bun:test";
import cases from "./cad-private-receipt-cases.json" with {type:"json"};
import {privateCadReceiptNamesMatchV1} from "./cad-private-receipt-contract.ts";
test("explicit private receipt and witness identify one fresh producer",()=>{for(const row of cases)expect(privateCadReceiptNamesMatchV1(row.receipt,row.witness)).toBe(row.accepted);});
