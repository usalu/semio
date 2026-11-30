import{expect,test}from"bun:test";
import{normalizeCargoLaunchEnvironmentV1}from"../🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import policy from"../🔣️.json"with{type:"json"};
import cases from"./🧫️fixtures/🔣️.json"with{type:"json"};

test("the policy satisfies its schema",()=>{expect(validateJsonSchemaSubset(schema,policy)).toEqual([]);});

test("a python-started and a shell-started launch normalize to the same environment, deliberate SDKs stay",()=>{
 for(const row of cases)expect({...normalizeCargoLaunchEnvironmentV1(row.environment,row.platform)},row.name).toEqual(row.expected);
 const shell={PATH:"/usr/bin"},python={...shell,SDKROOT:"/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk",CPATH:"/usr/local/include",LIBRARY_PATH:"/usr/local/lib"};
 expect({...normalizeCargoLaunchEnvironmentV1(python,"darwin")}).toEqual({...normalizeCargoLaunchEnvironmentV1(shell,"darwin")});
});
