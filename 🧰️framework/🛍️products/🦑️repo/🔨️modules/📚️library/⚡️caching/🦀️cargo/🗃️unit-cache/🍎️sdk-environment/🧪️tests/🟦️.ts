import{afterAll,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync}from"node:fs";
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

const oracle={
 defaultSdk:/^(?:\/Library\/Developer\/CommandLineTools|\/Applications\/Xcode[^/]*\.app\/Contents\/Developer)(?:\/Platforms\/MacOSX\.platform\/Developer)?\/SDKs\/MacOSX\.sdk$/u,
 CPATH:/^\/usr\/local\/include$/u,
 LIBRARY_PATH:/^\/usr\/local\/lib$/u,
 MANPATH:/^(?:(?:\/Library\/Developer\/CommandLineTools|\/Applications\/Xcode[^/:]*\.app\/Contents\/Developer)[^:]*:?)+$/u
};
const oracleNormalize=(environment:Record<string,string|undefined>)=>{
 const sdk=environment.SDKROOT;
 if(sdk===undefined||!oracle.defaultSdk.test(sdk))return environment;
 const kept={...environment};delete kept.SDKROOT;
 for(const name of ["CPATH","LIBRARY_PATH","MANPATH"] as const){const value=kept[name];if(value!==undefined&&oracle[name].test(value))delete kept[name];}
 return kept;
};

test("the data-driven rules equal the regular expressions they replace on default, versioned and malformed values",()=>{
 const sdks=["/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk","/Library/Developer/CommandLineTools/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk","/Applications/Xcode.app/Contents/Developer/SDKs/MacOSX.sdk","/Applications/Xcode-beta.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk","/Applications/Xcode/x.app/Contents/Developer/SDKs/MacOSX.sdk","/Applications/Xcode.app/Contents/Developer/SDKs/MacOSX15.sdk","/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk/","/opt/SDKs/MacOSX.sdk",""];
 const manpaths=["/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk/usr/share/man:/Library/Developer/CommandLineTools/usr/share/man:","/Applications/Xcode.app/Contents/Developer/usr/share/man","/Applications/Xcode-beta.app/Contents/Developer/usr/share/man:","/Applications/Xcode/x.app/Contents/Developer/usr/share/man","/usr/share/man","/Library/Developer/CommandLineTools/usr/share/man:/usr/share/man",":","","/Library/Developer/CommandLineTools"];
 const values=["/usr/local/include","/usr/local/lib","/opt/homebrew/include",""];
 for(const sdk of sdks.filter(sdk=>oracle.defaultSdk.test(sdk)||!existsSync(sdk)))for(const man of manpaths)for(const value of values){
  const environment={PATH:"/usr/bin",SDKROOT:sdk,CPATH:value,LIBRARY_PATH:value,MANPATH:man};
  expect({...normalizeCargoLaunchEnvironmentV1(environment,"darwin")},JSON.stringify(environment)).toEqual(oracleNormalize(environment));
 }
});
