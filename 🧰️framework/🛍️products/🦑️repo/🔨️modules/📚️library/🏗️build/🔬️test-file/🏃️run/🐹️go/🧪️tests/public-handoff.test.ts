import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {isAbsolute,join,resolve,sep} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import schema from "../🔣️.json" with {type:"json"};
import neutral from "./outer-plan.json" with {type:"json"};
import fixture from "./public-handoff.json" with {type:"json"};

test("the public test-file routes the admitted exact Go child before its ordinary fallback",async()=>{
 using database=new Database(":memory:");
 const select=database.query<{native:number;fallback:number;declared:number},[string,number,string,string]>(`select
  (?1='off' and ?2 and ?3='exact') as native,
  (not (?1='off' and ?2 and ?3='exact') or ?4='unavailable') as fallback,
  (?1='off' and ?2) as declared`);
 const root=resolve("go-fixture"),launcher=join(root,"repo"),port=schema.definitions.Port.const;
 const [file,directory,packageArg]=neutral.cases[0]!.routes![0]!;
 const selection={directory,manifest:directory+"/go.mod",arguments:["test",packageArg],program:"go"};
 const route={file,mode:"go",table:null,runner:"go-test",selection};
 const exact=["repo","tools","exec","--cwd",resolve(root,directory),"go","--","test",packageArg];
 const state={row:fixture[0]!,calls:[] as {program:string;args:string[];cwd:string}[]};
 const rejected=Object.assign(Error("test child stopped"),{outcome:{status:1,signal:null as string|null}});
 const api=await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["nativeGoTestFileLaunchV1","runGoTestFileV1"],{
  port,isAbsolute,resolve,sep,realpathSync:(path:string)=>path,
  registeredToolExecutableV1:()=>launcher,checkScriptInvocation:()=>{},
  isOwnedCommandFailureV1:(error:unknown)=>error===rejected,readTestShardV1:()=>undefined,testReportPathV1:()=>undefined,
  async runRepositoryCommand(_original:unknown,program:string,args:string[],cwd:string,label:string,policy:{maximumElapsedMilliseconds:number},options:{stdout:string;env:Record<string,string>}){
   state.calls.push({program,args,cwd});
   expect(label).toBe("test-file-go-test");expect(policy.maximumElapsedMilliseconds).toBe(9000);expect(options.stdout).toBe("stderr");
   if(program!==launcher)return;
   expect(JSON.parse(options.env[port.request]!)).toEqual({version:1,file,selection});
   if(state.row.outcome!=="pass"){
    rejected.outcome={status:state.row.outcome==="failure"?1:75,signal:state.row.outcome==="signal"?"SIGTERM":null};
    throw rejected;
   }
  },
 });
 const production=await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["testFileDeclareLaunchesV1","runSelectionV1"],{...api,repoTestArtifactEnvironment:(_root:string,_label:string,environment:object)=>environment});
 for(const row of fixture){
  state.row=row;state.calls.length=0;
  const environment={[port.environment]:launcher,SEMIO_SOURCE_SNAPSHOT_MODE:row.source,...row.grant?{SEMIO_HOST_CAPACITY_GRANT:"fixture-grant"}:{}};
  const expected=select.get(row.source,Number(row.grant),row.authority,row.outcome)!;
  expect(Boolean(expected.native),row.name).toBe(row.native);expect(Boolean(expected.fallback),row.name).toBe(row.fallback);
  expect(api.nativeGoTestFileLaunchV1(root,route,environment)).toEqual(expected.declared?exact:undefined);
  expect((await production.testFileDeclareLaunchesV1({launches:[]},route,root,environment)).launches).toEqual(expected.declared?[exact]:[]);
  const original={capabilities:{launches:[row.authority==="exact"?exact:["repo","tools","exec","--cwd",root,"go","--","test",packageArg]]}};
  const result=production.runSelectionV1(original,root,route,environment,9000,0,()=>{});
  if(row.outcome==="failure"||row.outcome==="signal")await expect(result).rejects.toBe(rejected);
  else await result;
  expect(state.calls).toEqual([
   ...row.native?[{program:launcher,args:[port.argument],cwd:root}]:[],
   ...row.fallback?[{program:"go",args:["test",packageArg],cwd:resolve(root,directory)}]:[],
  ]);
 }
});
