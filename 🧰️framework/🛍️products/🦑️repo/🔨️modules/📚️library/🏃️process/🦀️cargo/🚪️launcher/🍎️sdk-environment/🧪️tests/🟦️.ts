import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{normalizeCargoLaunchEnvironmentV1}from"../🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import policy from"../🔣️.json"with{type:"json"};
import cases from"./🧫️fixtures/🔣️.json"with{type:"json"};

type Layout={directories:string[];links:Record<string,string>};
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const build=(layout:Layout|undefined):string=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"sdk-environment-")));scratch.push(root);
 for(const directory of layout?.directories??[])mkdirSync(join(root,directory),{recursive:true});
 for(const[link,target]of Object.entries(layout?.links??{})){mkdirSync(dirname(join(root,link)),{recursive:true});symlinkSync(target,join(root,link));}
 return root;
};
const fill=(values:Record<string,string|undefined>,root:string)=>Object.fromEntries(Object.entries(values).map(([name,value])=>[name,value?.replaceAll("⟨root⟩",root)]));

test("the policy satisfies its schema",()=>{expect(validateJsonSchemaSubset(schema,policy)).toEqual([]);});

test("a python-started and a shell-started launch normalize to the same environment, deliberate SDKs stay",()=>{
 for(const row of cases){const root=build((row as {layout?:Layout}).layout);expect({...normalizeCargoLaunchEnvironmentV1(fill(row.environment,root),row.platform)},row.name).toEqual(fill(row.expected,root));}
 const shell={PATH:"/usr/bin"},python={...shell,SDKROOT:"/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk",CPATH:"/usr/local/include",LIBRARY_PATH:"/usr/local/lib"};
 expect({...normalizeCargoLaunchEnvironmentV1(python,"darwin")}).toEqual({...normalizeCargoLaunchEnvironmentV1(shell,"darwin")});
});
