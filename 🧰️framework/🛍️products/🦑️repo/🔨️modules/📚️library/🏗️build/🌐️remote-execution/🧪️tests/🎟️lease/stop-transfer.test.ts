import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {AsyncLocalStorage} from "node:async_hooks";
import {join,sep} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import {requireRemoteExecutionShapeV1} from "../../🟦️.ts";
import fixture from "./stop-transfer.json" with {type:"json"};

test("a held fleet lease stop reaches its own settled worker and pending transfer",async()=>{
 using sql=new Database(":memory:");
 const oracle=sql.query<{status:string;child:number;transfer:number},[string,string]>(`select
  case ?2 when 'lease' then 'refused' when 'caller' then 'cancelled' else 'completed' end as status,
  (?1<>'before') as child, (?1 in ('during','normal')) as transfer`);
 const action=Symbol(),command=Symbol(),directory=Symbol(),raw={exitCode:0,stdout:new Uint8Array(),stderr:new Uint8Array(),timedOut:false,cancelled:false};
 const traces=new AsyncLocalStorage<{events:string[];stop:()=>void;row:typeof fixture[number];lease:AbortController}>();
 const trace=()=>traces.getStore()!;
 const peerReady=Promise.withResolvers<void>(),revoked=Promise.withResolvers<void>();
 const api=await loadProductFunctionsV1(new URL("../../👷️worker/🟦️.ts",import.meta.url),["executeRemoteExecutionActionV1"],{
  join,sep,
  randomBytes:()=>Buffer.from("unique"),
  OFFLOAD_POLICY_V1:{root:{report:"REPORT",placeholder:"<root>"}},
  REAPI_V1:{action,command,directory},mkdir:async()=>{},realpath:async(path:string)=>path,readFile:async()=>new Uint8Array(),rm:async()=>{trace().events.push("work-cleanup");},
  decodeProtobufV1:(schema:symbol)=>schema===action?{command_digest:{hash:"a".repeat(64),size_bytes:0}}:schema===command?{arguments:["checkout"],environment_variables:[],output_files:[],output_paths:[],output_directories:[],working_directory:""}:{files:[],directories:[],symlinks:[]},
  encodeProtobufV1:()=>new Uint8Array([5]),
  remoteExecutionMatchPropertiesV1:()=>[],checkoutTestCapabilityRequestedV1:()=>false,checkoutTestProgramIsV1:(program:string)=>program==="checkout",
  validateCheckoutTestActionV1:()=>undefined,retainedRustProgramIsV1:()=>false,retainedRustCapabilityRequestedV1:()=>false,
  expandRemoteExecutionRootV1:(value:string)=>value,remoteExecutionToolOfProgramV1:()=>undefined,parseCommandProgramV1:()=>undefined,
  createCheckoutTestChunkWriterV1:()=>({close:async()=>{trace().events.push("closed-log");}}),
  readRemoteExecutionPolicyV1:()=>({worker:{outage:{seconds:0}}}),
  async execute(){
   trace().events.push("child");
   if(trace().row.when==="settled")trace().stop();
   return raw;
  },
 });
 const {createRemoteExecutionLeaseV1}=await loadProductFunctionsV1(new URL("../../🛰️agent/🎟️lease/🟦️.ts",import.meta.url),["createRemoteExecutionLeaseV1"],{
  newHostCapacityIdV1:()=>trace().row.stop+"-grant",
  remoteExecutionLeaseLearnedV1:()=>undefined,
  async tryHoldHostCapacityV1(options:{request:{id:string;fixedMegabytes:number}},run:(handle:object)=>Promise<void>){
   expect(options.request.fixedMegabytes).toBe(2048);
   const {id}=options.request,owned=trace(),handle={id,environment:{grant:id},preempted:owned.lease.signal};
   return {admit:true,finished:run(handle).finally(()=>{owned.events.push("released");})};
  },
 });
 const reserve=createRemoteExecutionLeaseV1({directory:"fixture",policy:{},environment:{},view:()=>{},now:Date.now,control:{}});
 const runCase=async(row:typeof fixture[number])=>{
  const events:string[]=[],lease=new AbortController(),caller=new AbortController(),reason=Error(row.stop);
  const expected=oracle.get(row.when,row.stop)!,stop=()=>{if(row.stop==="lease")lease.abort(reason);else if(row.stop==="caller")caller.abort(reason);};
  if(row.when==="before")stop();
  return traces.run({events,lease,stop,row},async()=>{
   const grant=await reserve({megabytes:2048,observedMegabytes:()=>0},async(reservation:object)=>{
    const result=await api.executeRemoteExecutionActionV1({
     signal:caller.signal,reservation,timeoutSeconds:2,directory:"fixture",workerName:"worker",inlineOutputBytes:100,instance:"fixture",
     action:{hash:"a".repeat(64),size:0},blobs:{bytes:async()=>new Uint8Array()},content:{async read(){events.push("input");return new Uint8Array();}},
     checkoutTests:{async begin(_bytes:Uint8Array,signal:AbortSignal){
      return {kind:"run",argv:["mock-child"],env:{},cwd:"fixture",async finish(){
       events.push("transfer");
       try{
        if(row.when==="during"){
         if(row.stop==="lease")await peerReady.promise;
         const open=Promise.withResolvers<void>(),abort=()=>open.reject(signal.reason);
         signal.addEventListener("abort",abort,{once:true});
         try{stop();await Promise.race([open.promise,Bun.sleep(30)]);}
         finally{signal.removeEventListener("abort",abort);}
        }
        if(row.when==="normal"){peerReady.resolve();await revoked.promise;}
        signal.throwIfAborted();
        events.push("published");
        return raw;
       }finally{events.push("transfer-cleanup");if(row.when==="during"&&row.stop==="lease")revoked.resolve();}
      },dispose(){events.push("checkout-cleanup");},
      async onEnd(how:string){events.push("end:"+how);}};
     }},
    });
    events.push("terminal");
    expect(result.outcome,row.name+" "+JSON.stringify(result.status)+" "+events.join(",")).toBe(expected.status);
    const report={version:1,...result,actionResult:result.actionResult===null?null:Buffer.from(result.actionResult).toString("base64")};
    expect(()=>requireRemoteExecutionShapeV1("TaskResult",report,row.name)).not.toThrow();
    if(row.stop==="lease")expect(result.refusal,row.name).toBe("memory");
    if(row.stop!=="none")expect(result.actionResult,row.name).toBeNull();
   });
   await grant.finished;
   expect(caller.signal.aborted,row.name).toBe(row.stop==="caller");
   expect(lease.signal.aborted,row.name).toBe(row.stop==="lease");
   expect(events.filter(event=>event==="child").length,row.name).toBe(expected.child);
   expect(events.filter(event=>event==="transfer").length,row.name).toBe(expected.transfer);
   expect(events.filter(event=>event==="published").length,row.name).toBe(Number(row.stop==="none"));
   expect(events.filter(event=>event==="end:cancelled").length,row.name).toBe(Number(row.when!=="before"&&row.stop!=="none"));
   expect(events.slice(-3),row.name).toEqual(["work-cleanup","terminal","released"]);
   if(row.when==="before")expect(events,row.name).not.toContain("input");
   if(row.when==="during")expect(events.indexOf("transfer-cleanup"),row.name).toBeLessThan(events.indexOf("released"));
  });
 };
 await Promise.all(fixture.map(runCase));
});
