/** 🔥️ Contract: a known scope books the peak measured for loads that start from the warm memo of an earlier finished load (memo restore plus the delta), the cold peak until one is measured, and nothing measured for a scope that never finished a load; equal to an independent Python oracle.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{SLICE_WARM_SCOPE_SUFFIX_V1,sliceWarmBookingV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import cases from"./🔣️.json";

test("the warm booking equals the Python oracle and a measured warm peak replaces the cold one",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as [boolean,number][];
 cases.forEach((item,at)=>{const got=sliceWarmBookingV1({coldMegabytes:item.cold,warmMegabytes:item.warm});expect([got.warm,got.measuredMegabytes],item.name).toEqual(expected[at]!);});
 expect(expected[2]).toEqual([true,900]);expect(expected[4]).toEqual([false,0]);
});

test("the warm scope is the plain scope with a NUL suffix, so the two never share a learned class",()=>{
 expect(SLICE_WARM_SCOPE_SUFFIX_V1).toBe("\u0000warm");expect("a"+SLICE_WARM_SCOPE_SUFFIX_V1).not.toBe("a");
});
