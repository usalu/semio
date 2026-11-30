/** 🏔️ Contract: the unit-cache budgets a unit without `--crate-type` (a `--test` executable) like the warden does, as a linked `final` unit, and a library unit as `library`.
 * @see ../../📜️script.ts */
import {expect,test} from "bun:test";
import {ADMISSION_POLICY_V1,unitBudgetKindV1,unitBudgetMegabytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {compileUnitOfCommandV1,LINKED_CRATE_TYPES_V1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts";
import {unitCeilingKeyV1} from "../../📜️script.ts";

const policy=ADMISSION_POLICY_V1.unitCeiling;

test("a test executable is a final unit with the final budget",()=>{
 const key=unitCeilingKeyV1("utilities",undefined,"prototype",[]);
 expect(key).toBe("utilities@utilities|host|prototype|bin");
 expect(unitBudgetKindV1(key)).toBe("final");
 expect(unitBudgetMegabytesV1(policy,key)).toBeGreaterThan(unitBudgetMegabytesV1(policy,unitCeilingKeyV1("utilities",undefined,"prototype",["rlib"])));
});

test("a library unit stays a library unit and an explicit linked type stays final",()=>{
 expect(unitBudgetKindV1(unitCeilingKeyV1("utilities","host","prototype",["lib"]))).toBe("library");
 expect(unitBudgetKindV1(unitCeilingKeyV1("plugin","wasm32-wasip2","prototype",["cdylib"]))).toBe("final");
 expect(unitCeilingKeyV1("a",undefined,undefined,["rlib","lib"])).toBe("a@a|host|-|rlib,lib");
});

test("the unit cache and the warden agree on the kind of a test unit",()=>{
 const warden=compileUnitOfCommandV1("rustc --crate-name utilities --test src/lib.rs")!;
 expect(warden.types.some(type=>LINKED_CRATE_TYPES_V1.includes(type))).toBe(true);
 expect(unitBudgetKindV1(unitCeilingKeyV1(warden.crate,undefined,"prototype",[]))).toBe("final");
 expect(unitBudgetKindV1(unitCeilingKeyV1(warden.crate,undefined,"prototype",warden.types))).toBe("final");
});
