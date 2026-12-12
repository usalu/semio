import{expect,test}from"bun:test";
import{requireNxAuthorizerWorkerRolesDispatchedV1}from"../../🟦️.ts";

/** 🚪️ Contract: a capture refuses a declared worker role its command entry does not dispatch, in English and German, and passes when every role is dispatched or no entry is captured.
 * @see ../../🟦️.ts */
const ENTRY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📥️entry/🟦️.ts",text=(value:string)=>new TextEncoder().encode(value);
const role=text('export const WALK_FARM_CHILD_ROLE_V1="--semio-role=walk-farm-child";');
test("a dispatched role passes",()=>{expect(()=>requireNxAuthorizerWorkerRolesDispatchedV1(new Map([[ENTRY,text("args[0]===WALK_FARM_CHILD_ROLE_V1")],["a/🪆️captured/🟨️.mjs",role]]),{})).not.toThrow();});
test("an undispatched role is refused in both languages",()=>{expect(()=>requireNxAuthorizerWorkerRolesDispatchedV1(new Map([[ENTRY,text("args[0]===SLICE_WORKER_ROLE_V1")],["a/🪆️captured/🟨️.mjs",role]]),{})).toThrow(/--semio-role=walk-farm-child[\s\S]*Arbeiterrollen/u);});
test("a capture without the command entry passes",()=>{expect(()=>requireNxAuthorizerWorkerRolesDispatchedV1(new Map([["a/🪆️captured/🟨️.mjs",role]]),{})).not.toThrow();});
