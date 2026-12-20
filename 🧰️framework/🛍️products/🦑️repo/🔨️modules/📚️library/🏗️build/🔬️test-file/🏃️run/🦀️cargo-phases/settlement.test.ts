import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {isAbsolute,join} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};
import fixture from "./settlement.json" with {type:"json"};

test("settles the admitted native Cargo worker once",async()=>{
 using database=new Database(":memory:");
 const qualified=database.query<{native:number},[number,number]>("select (?1 and ?2) as native");
 const settle=database.query<{result:string},[number,number,string,number,string]>(`select case
  when not ?1 then 'fallback' when ?2 then 'cancelled'
  when ?3='signal' then 'child' when ?3='75' and not ?4 then 'fallback'
  when ?3='76' then 'phase' when ?3<>'0' then 'child'
  when ?5<>'valid' then 'invalid' else 'native' end as result`);
 const {Port:{const:port},VerdictPort:{const:verdictPort}}=schema.definitions;
 const root=isAbsolute("/fixture")?"/fixture":join(process.cwd(),"fixture"),executable=join(root,"repo"),artifacts=join(root,"artifacts"),scratch=join(artifacts,"cv-fixture"),file=join(scratch,"counts.json");
 const arguments_=["cargo","--store=shared","--configuration=prototype","--","test","-p","example","--lib","--message-format=json-render-diagnostics"];
 const child=Object.assign(Error("child result"),{outcome:{status:0,signal:null as string|null}}),cancelled=Error("Original cancelled"),invalid=Error("verdict unavailable");
 const verdict={version:1,counts:{pass:2,fail:0}};
 const state={row:fixture[0]!,calls:0,reads:0,cleaned:0,seen:[] as unknown[]};
 const api=await loadProductFunctionsV1(new URL("./native.ts",import.meta.url),["runNativeCargoTestFileV1"],{
  port,verdictPort,join,isAbsolute,
  readTestShardV1:()=>undefined,testReportPathV1:()=>undefined,registeredToolExecutableV1:()=>executable,
  isOwnedCommandFailureV1:(error:unknown)=>error===child,
  checkScriptInvocation:()=>{if(state.row.cancelled&&state.calls!==0)throw cancelled;},
  mkdtemp:async()=>{if(!state.row.scratch)throw Error("cannot create private scratch");return scratch;},
  rm:async(path:string)=>{expect(path).toBe(scratch);state.cleaned++;},
  lstat:async(path:string)=>{
   expect(path).toBe(file);
   if(state.row.file==="absent")throw Object.assign(Error("missing"),{code:"ENOENT"});
   if(state.row.file==="unreadable")throw Object.assign(Error("unreadable"),{code:"EACCES"});
   return {};
  },
  readVerdict:async(path:string)=>{expect(path).toBe(file);state.reads++;if(state.row.file!=="valid")throw invalid;return verdict;},
  observeCargoTestStartV1:()=>()=>{},
  refuseBuildV1:()=>invalid,
  runRepositoryCommand:async(_original:unknown,program:string,args:string[],cwd:string,_label:string,_policy:unknown,options:{env:Record<string,string>})=>{
   state.calls++;
   expect([program,args,cwd]).toEqual([executable,[port.argument],root]);
   expect(JSON.parse(options.env[port.request]!)).toEqual({version:1,arguments:arguments_,preparationMs:100,executionMs:50,verdict:file});
   if(state.row.status==="0")return;
   child.outcome={status:state.row.status==="signal"?75:Number(state.row.status),signal:state.row.status==="signal"?"SIGTERM":null};
   throw child;
  },
 });
 for(const row of fixture){
  Object.assign(state,{row,calls:0,reads:0,cleaned:0,seen:[]});
  const native=qualified.get(Number(row.bound),Number(row.scratch))!.native;
  const expected=settle.get(native,Number(row.cancelled),row.status,Number(row.file!=="absent"),row.file)!.result;
  expect(expected,row.name).toBe(row.result);
  const environment={[port.environment]:executable,[verdictPort.environment]:row.bound?executable:undefined,SEMIO_TEST_ARTIFACT_DIR:artifacts};
  let result:unknown;
  try{result=await api.runNativeCargoTestFileV1({},root,arguments_,"test-file-cargo",environment,100,50,()=>{},(value:unknown)=>state.seen.push(value));}
  catch(error){result=error;}
  const phase=port.phaseErrors["76"];
  if(expected==="phase")expect((result as Error).message,row.name).toBe(phase);
  else expect(result,row.name).toBe(({fallback:false,native:true,child,cancelled,invalid} as Record<string,unknown>)[expected]);
  expect(state.calls,row.name).toBe(native);
  expect(state.cleaned,row.name).toBe(native);
  if(expected==="fallback"&&native)expect(state.seen.at(-1),row.name).toBeUndefined();
  if(native&&row.file==="valid"&&!row.cancelled&&row.status!=="signal"&&row.status!=="75")expect(state.seen.at(-1),row.name).toEqual(verdict);
  if(row.cancelled||row.status==="signal"||row.status==="75")expect(state.reads,row.name).toBe(0);
 }
});
