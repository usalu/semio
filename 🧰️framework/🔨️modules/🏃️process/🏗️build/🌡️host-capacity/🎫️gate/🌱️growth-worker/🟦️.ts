import {realHostScheduleV1} from "../⏱️schedule/🟦️.ts";
import type {HostScheduleV1} from "../📋️contract/🟦️.ts";
import {spawn,type ChildProcessWithoutNullStreams} from "node:child_process";
import {createInterface} from "node:readline";
import {join} from "node:path";
import {isDeepStrictEqual} from "node:util";
import {systemAncestryV1} from "../../../../🪪️agent-sessions/🧭️ancestry/🟦️.ts";
import {processIdentityVerdictV1,readProcessStartV1} from "../../../../🔖️identity/🟦️.ts";
import {readBoundedRecordV1} from "../../../../../📁️filesystem/🧾️observation/🟦️.ts";
import {hostGrowthLabelV1,isHostCapacityV1,type HostGrantV1} from "../../📏️decision/🟦️.ts";
import {boundedLinesV1} from "../../../../📥️capture/📄️lines/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import ledger from "../🧬️schema/ledger.json" with {type:"json"};
import growthProtocol from "./🧬️schema/🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import { refuseProcessV1 } from "../../../../📖️texts/🟦️.ts";

type Environment = Readonly<Record<string,string|undefined>>;
type Request = Readonly<{environment:Environment;directory:string;id:string;megabytes:number;floorMegabytes:number;session?:Readonly<{address:string;weight:number}>;signal:AbortSignal;waitMilliseconds:number;write:(line:string)=>void;schedule?:HostScheduleV1}>;
type Held = Readonly<{granted:true;megabytes:number;release:()=>void;revoked:AbortSignal}>;
type Refusal = Readonly<{granted:false;reason:"cancelled"|"timeout"|"contract-mismatch"}>;
type Launch = (program:string,args:readonly string[],env:Environment)=>ChildProcessWithoutNullStreams;
type Attest = (input:Request,pid:number,megabytes:number)=>Promise<boolean>;
const protocol=schema.definitions.Protocol.const;
const attestBooking:Attest = async(input,pid,megabytes)=>{
  const parent=input.environment[protocol.grantEnvironment];
  const id=megabytes===0?parent:input.id;
  if(id===undefined||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(id))return false;
  const path=join(input.directory,ledger.const.grantsDirectory,id+".json");
  const file=await readBoundedRecordV1(path,protocol.maximumFileBytes,{signal:input.signal,physical:true});
  if(!file)return false;
  const row:unknown=JSON.parse(file.text);
  if(!isHostCapacityV1("Grant",row))return false;
  const grant=row as HostGrantV1;
  if(megabytes===0){
    const plan=input.environment[protocol.planEnvironment],issued=(row as {plan?:unknown}).plan,startMs=grant.startMs;
    return grant.id===parent&&grant.rebuildScope===parent&&grant.rebuildScopeMode==="fixed-retained"
      && grant.retainReservation===true&&grant.lentSinceMs===undefined&&grant.quiet!==true&&grant.holder===undefined&&grant.handover===undefined
      && plan!==undefined&&issued!==undefined&&isDeepStrictEqual(JSON.parse(plan),issued)
      && startMs!==undefined&&systemAncestryV1().some(ancestor=>ancestor.pid===grant.pid)
      && processIdentityVerdictV1({pid:grant.pid,startMs},readProcessStartV1(grant.pid))==="same";
  }
  const label=parent===undefined?"unit-growth":hostGrowthLabelV1(parent);
  return grant.id===input.id&&grant.pid===pid&&grant.operation==="cargo-growth"&&grant.label===label&&grant.reservedMegabytes===megabytes;
};
/** 🧷️ Whether a worker may borrow this grant row as the parent of a supplemental booking: a plain or the fixed native rebuild scope, and an issued plan or a retained reservation. The twin of `borrowable_parent` of the ledger crate; both read the one corpus.
 * @see ../📜️receipt/🤝️borrow/🧪️tests/borrowable-parent.json */
export function growthParentBorrowableV1(grant:Readonly<Record<string,unknown>>):boolean{
  const plain=grant.rebuildScope===undefined&&grant.rebuildScopeMode===undefined;
  const fixed=grant.rebuildScopeMode==="fixed-retained"&&grant.rebuildScope===grant.id&&typeof grant.id==="string"&&grant.operation==="command"
    &&grant.priority==="interactive"&&grant.retainReservation===true&&grant.jobs===1&&typeof grant.reservedMegabytes==="number"&&grant.reservedMegabytes>0
    &&grant.quiet!==true&&["lentSinceMs","handover","holder","rebuildBookedAtMs","wantedMegabytes","foreign"].every(key=>grant[key]===undefined)
    &&isHostCapacityV1("Plan",grant.plan)&&(grant.plan as {fixedMegabytes:number;memoryMegabytes:number}).fixedMegabytes===0&&(grant.plan as {memoryMegabytes:number}).memoryMegabytes===grant.reservedMegabytes;
  return (plain||fixed)&&(grant.plan!==undefined||grant.retainReservation===true);
}

const independentEnvironment=async(input:Request):Promise<Environment>=>{
  const parent=input.environment[protocol.grantEnvironment];
  if(parent===undefined||!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(parent))return input.environment;
  let row:unknown;
  try{
    const file=await readBoundedRecordV1(join(input.directory,ledger.const.grantsDirectory,parent+".json"),protocol.maximumFileBytes,{signal:input.signal,physical:true});
    row=file?JSON.parse(file.text):undefined;
  }catch{return input.environment;}
  if(!isHostCapacityV1("Grant",row)||growthParentBorrowableV1(row as Record<string,unknown>))return input.environment;
  const {[protocol.grantEnvironment]:_grant,[protocol.planEnvironment]:_plan,...independent}=input.environment;
  return independent;
};
const launchWorker:Launch = (program,args,env) => spawn(program,args,{env,windowsHide:true,stdio:["pipe","pipe","pipe"]});
const refusal = (reason:Refusal["reason"]):Refusal => Object.freeze({granted:false,reason});
const invalidFrame = () => refuseProcessV1("invalid","build.invalid-native-capacity-growth-response");

/** 🌱️ Books physical supplemental capacity until the owning compiler scope sends EOF. */
export async function holdPhysicalGrowthV1(input:Request,launch:Launch=launchWorker,attest:Attest=attestBooking):Promise<Held|Refusal>{
  const schedule=input.schedule??realHostScheduleV1;
  if(input.signal.aborted)return refusal("cancelled");
  if(input.waitMilliseconds<=0)return refusal("timeout");
  if(!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(input.id))throw invalidFrame();
  const executable=input.environment.SEMIO_TOOL_REPO;
  if(!executable)throw refuseProcessV1("invalid","build.registered-repo-executable-required-for-native-capacity");
  const environment=await independentEnvironment(input);
  const booked={...input,environment};
  const env={...environment,[protocol.directoryEnvironment]:input.directory};
  const args=[ledger.const.holdGrowthWorker,input.id,String(input.megabytes),String(input.floorMegabytes)];
  if(input.session)args.push(input.session.address,String(input.session.weight));
  const child=launch(executable,args,env);
  const revoked=new AbortController();
  const report=(line:string)=>{try{input.write(line);}catch{}};
  const stderr=createInterface({input:child.stderr,crlfDelay:Infinity});
  stderr.on("line",report);
  return new Promise((resolve,reject)=>{
    let ready=false,ending=false,closed=false,stop:Refusal["reason"]|undefined,failure:unknown;
    let reap:(()=>void)|undefined;
    const finish=()=>{
      if(ending||closed)return;
      ending=true;
      reap=schedule.after(()=>{if(!closed)child.kill("SIGKILL");},schema.definitions.Limits.const.commandTimeoutMilliseconds);
      child.stdin.end();
    };
    const cancel=()=>{stop="cancelled";finish();};
    const deadline=schedule.after(()=>{stop="timeout";finish();},input.waitMilliseconds);
    input.signal.addEventListener("abort",cancel,{once:true});
    const fail=(error:unknown)=>{
      if(ready){if(!ending){revoked.abort(error);finish();}return;}
      failure??=error;
      finish();
    };
    child.stdin.on("error",fail);
    stderr.on("error",fail);
    child.once("error",fail);
    child.once("close",(status,signal)=>{
      closed=true;
      reap?.();
      deadline();
      input.signal.removeEventListener("abort",cancel);
      stderr.close();
      const terminal=status??signal;
      const error=refuseProcessV1("failed","build.native-capacity-growth-worker-exited",{terminal:String(terminal)});
      if(ready){
        if(!ending)revoked.abort(error);
      }else if(stop!==undefined)resolve(refusal(stop));
      else if(failure===undefined&&status===growthProtocol.const.contractMismatchExit)resolve(refusal("contract-mismatch"));
      else reject(failure??error);
    });
    if(input.signal.aborted)cancel();
    void (async()=>{
      for await(const line of boundedLinesV1(child.stdout,{maximumLineBytes:256,maximumLines:2})){
        if(ending||closed)continue;
        const row:unknown=JSON.parse(line);
        if(ready){
          if(validateJsonSchemaSubset(ledger.definitions.GrowthStop,row).length)throw invalidFrame();
          const notice=row as {id:string;stop:string};
          if(notice.id!==input.id)throw invalidFrame();
          revoked.abort(refuseProcessV1("failed","build.native-capacity-growth-stopped",{stop:String(notice.stop)},{cause:notice.stop}));
          continue;
        }
        if(validateJsonSchemaSubset(ledger.definitions.GrowthReady,row).length)throw invalidFrame();
        const booking=row as {id:string;megabytes:number};
        if(booking.id!==input.id||booking.megabytes>input.megabytes||booking.megabytes<(input.floorMegabytes||input.megabytes))throw invalidFrame();
        if(child.pid===undefined||!await attest(booked,child.pid,booking.megabytes))throw invalidFrame();
        if(ending||closed)continue;
        if(child.exitCode!==null||child.signalCode!==null)throw invalidFrame();
        ready=true;
        deadline();
        input.signal.removeEventListener("abort",cancel);
        resolve(Object.freeze({granted:true,megabytes:booking.megabytes,release:finish,revoked:revoked.signal}));
      }
    })().catch(fail);
  });
}
