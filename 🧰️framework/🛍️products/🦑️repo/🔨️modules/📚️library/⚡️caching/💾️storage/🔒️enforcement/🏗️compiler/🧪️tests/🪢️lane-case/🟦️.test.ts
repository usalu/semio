import {expect,test} from "bun:test";
import {repositoryCompilerCaseUsableV1,requireRepositoryCompilerCaseV1} from "../../🔠️case.ts";

const control=()=>({signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}}) as never;

test("a present funded lane admits a case-folding original, and non-darwin hosts never consult it",async()=>{
 await expect(requireRepositoryCompilerCaseV1("/none",control(),"linux",()=>false)).resolves.toBeUndefined();
 await expect(requireRepositoryCompilerCaseV1("/none",control(),"darwin",()=>true)).resolves.toBeUndefined();
 await expect(repositoryCompilerCaseUsableV1("/none",control(),"darwin",()=>true)).resolves.toBe(true);
});
