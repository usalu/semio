import{expect,test}from"bun:test";
import{persistentStateBindingChangeV1}from"../📥️recovery/🟦️.ts";
const expected={directory:"/store/persistent/development",policy:"a".repeat(64)},row={allocation:"b".repeat(32),...expected};
test("grown or remounted backing facts are no part of the immutable binding",()=>{
 const grown={...row,dev:99,ino:7,size:2**31,receipt:"c".repeat(64)};
 expect(persistentStateBindingChangeV1(expected,grown,{...row})).toBeUndefined();
 expect(persistentStateBindingChangeV1(expected,undefined,undefined)).toBeUndefined();
 expect(persistentStateBindingChangeV1(expected,{...row},undefined)).toBeUndefined();
});
test("a swapped directory, policy or allocation is refused with a bilingual reason naming the field",()=>{
 for(const[binding,intent,field]of[[{...row,directory:"/other"},row,"binding.directory"],[row,{...row,policy:"d".repeat(64)},"intent.policy"],[row,{...row,allocation:"e".repeat(32)},"binding.allocation"]]as const){const reason=persistentStateBindingChangeV1(expected,binding,intent);expect(reason).toContain(field);expect(reason).toMatch(/ but .* \/ .* aber | but .* \/ .* ist .*aber /);}
});
