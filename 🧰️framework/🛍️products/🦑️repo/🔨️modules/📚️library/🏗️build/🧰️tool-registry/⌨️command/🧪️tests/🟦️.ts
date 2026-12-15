import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import {parseArgs} from "node:util";
import{existsSync,mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import invalidOptions from "./option-boundary.json";
import cancellations from "./cancellation-status.json";
import fixture from"../🧫️fixtures/🔣️.json" with{type:"json"};
import{requiresNativeToolchainScopeV1,runToolsCommandV1}from"../🟦️.ts";
import{findToolV1,toolCommandNameV1,toolForCommandV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import{buildCapacityAskV1}from"../../../🌡️host-capacity/🟦️.ts";

/** 🧪️ Reads the SQL oracle row of an exit status into its type: an integer `exit`, anything else fails here, at the loader. */
const exitOf=(row:unknown):number=>{const exit=(row as {exit?:unknown}|null)?.exit;if(typeof exit!=="number"||!Number.isInteger(exit))throw new TypeError("oracle row without an integer exit");return exit;};
test("only Windows native compiler executions require held toolchain scope",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){const command=row.args[0],raw=row.args[1]==="--cwd"?row.args[3]:row.args[1],entry=raw?(findToolV1(raw)??toolForCommandV1(raw)):undefined,oracle=db.query("select ?1='win32' and ?2='exec' and (?3='cc' or (?3='cargo' and ?4='rustc')) accepted").get(row.platform,command,entry?.id??null,raw?toolCommandNameV1(raw):null) as{accepted:number};expect(Boolean(oracle.accepted)).toBe(row.scoped);expect(requiresNativeToolchainScopeV1(row.args,row.platform)).toBe(row.scoped);}}finally{db.close();}
});

test("captured compiler tool execution requests outer host capacity",()=>{
 const db=new Database(":memory:");try{for(const args of [["tools","exec","cc","--","--version"],["tools","exec","rustc","--","--version"],["preflight"]]){const ask=buildCapacityAskV1(args,{}),oracle=db.query("select 'command' operation").get() as{operation:string};expect(ask?.operation).toBe(oracle.operation);}}finally{db.close();}
});

test("an already cancelled tool command stops before toolchain effects",async()=>{
 const db=new Database(":memory:"),controller=new AbortController(),reason=Error("cancelled before admission");controller.abort(reason);try{const oracle=db.query("select 0 started").get() as{started:number};expect(oracle.started).toBe(0);await expect(runToolsCommandV1(["exec","cc","--","--version"],{environment:process.env,write:()=>{},signal:controller.signal})).rejects.toBe(reason);}finally{db.close();}
});

test("unrecognized tool options are refused before execution or admission",async()=>{
 const signal=AbortSignal.abort(Error("execution reached"));
 for(const head of invalidOptions){
  const reference=()=>{const {positionals}=parseArgs({args:head,allowPositionals:true,strict:true});return positionals.length===1;};
  let accepted=false;try{accepted=reference();}catch{}
  expect(accepted).toBe(false);
  await expect(runToolsCommandV1(["exec",...head,"--","--version"],{
   environment:{...process.env,SEMIO_LANGUAGE:"en"},write:()=>{},signal,
  })).rejects.toMatchObject({code:"usage",key:"tool-command.exec"});
 }
});

test("a stopped registered child returns the conventional cancellation exit",async()=>{
 const database=new Database(":memory:");
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"tool-stop-"));
 try{
  for(const [index,row] of cancellations.entries()){
   const controller=new AbortController(),started=join(directory,`started-${index}`);
   const body=`await Bun.write(${JSON.stringify(started)},"ready"); await Bun.sleep(20000)`;
   const result=runToolsCommandV1(["exec","--light","bun","--","--eval",body],{
    environment:{...process.env,SEMIO_LANGUAGE:row.language},write:()=>{},signal:controller.signal,
   }).then(exit=>({exit}),error=>({error}));
   try{
    const deadline=performance.now()+4000;
    while(!existsSync(started)&&performance.now()<deadline)await Bun.sleep(10);
    expect(existsSync(started),row.name).toBe(true);
    if(row.signal==="SIGINT"||row.signal==="SIGTERM")process.emit(row.signal,row.signal);
    else controller.abort(Error("caller cancelled"));
    const oracle:unknown=database.query("select 128 + ?1 as exit").get(row.signalNumber);
    expect(oracle).toEqual({exit:row.exit});
    expect(await result,row.name).toEqual({exit:exitOf(oracle)});
   }finally{
    controller.abort();
    await result;
   }
  }
 }finally{
  database.close();
  rmSync(directory,{recursive:true,force:true});
 }
},15000);
