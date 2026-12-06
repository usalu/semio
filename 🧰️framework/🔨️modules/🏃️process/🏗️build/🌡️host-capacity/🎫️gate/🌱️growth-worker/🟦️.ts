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
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

type Environment = Readonly<Record<string,string|undefined>>;
type Request = Readonly<{environment:Environment;directory:string;id:string;megabytes:number;floorMegabytes:number;session?:Readonly<{address:string;weight:number}>;signal:AbortSignal;waitMilliseconds:number;write:(line:string)=>void}>;
type Held = Readonly<{granted:true;megabytes:number;release:()=>void;revoked:AbortSignal}>;
type Refusal = Readonly<{granted:false;reason:"cancelled"|"timeout"}>;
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
const launchWorker:Launch = (program,args,env) => spawn(program,args,{env,windowsHide:true,stdio:["pipe","pipe","pipe"]});
const refusal = (reason:Refusal["reason"]):Refusal => Object.freeze({granted:false,reason});
const invalidFrame = () => Error("Invalid native capacity growth response. / Ungültige Antwort zur nativen Wachstumskapazität.");

/** 🌱️ Books physical supplemental capacity until the owning compiler scope sends EOF. */
export async function holdPhysicalGrowthV1(input:Request,launch:Launch=launchWorker,attest:Attest=attestBooking):Promise<Held|Refusal>{
  if(input.signal.aborted)return refusal("cancelled");
  if(input.waitMilliseconds<=0)return refusal("timeout");
  if(!new RegExp(schema.definitions.Grant.properties.id.pattern,"u").test(input.id))throw invalidFrame();
  const executable=input.environment.SEMIO_TOOL_REPO;
  if(!executable)throw Error("Registered Repo executable required for native capacity growth. / Für native Wachstumskapazität wird die registrierte Repo-Anwendung benötigt.");
  const env={...input.environment,[protocol.directoryEnvironment]:input.directory};
  const args=[ledger.const.holdGrowthWorker,input.id,String(input.megabytes),String(input.floorMegabytes)];
  if(input.session)args.push(input.session.address,String(input.session.weight));
  const child=launch(executable,args,env);
  const revoked=new AbortController();
  const report=(line:string)=>{try{input.write(line);}catch{}};
  const stderr=createInterface({input:child.stderr,crlfDelay:Infinity});
  stderr.on("line",report);
  return new Promise((resolve,reject)=>{
    let ready=false,ending=false,closed=false,stop:Refusal["reason"]|undefined,failure:unknown;
    let reap:ReturnType<typeof setTimeout>|undefined;
    const finish=()=>{
      if(ending||closed)return;
      ending=true;
      reap=setTimeout(()=>{if(!closed)child.kill("SIGKILL");},schema.definitions.Limits.const.commandTimeoutMilliseconds);
      reap.unref?.();
      child.stdin.end();
    };
    const cancel=()=>{stop="cancelled";finish();};
    const deadline=setTimeout(()=>{stop="timeout";finish();},input.waitMilliseconds);
    deadline.unref?.();
    input.signal.addEventListener("abort",cancel,{once:true});
    const fail=(error:unknown)=>{
      if(ready){if(!ending)revoked.abort(error);return;}
      failure??=error;
      finish();
    };
    child.stdin.on("error",fail);
    stderr.on("error",fail);
    child.once("error",fail);
    child.once("close",(status,signal)=>{
      closed=true;
      clearTimeout(reap);
      clearTimeout(deadline);
      input.signal.removeEventListener("abort",cancel);
      stderr.close();
      const terminal=status??signal;
      const error=Error("Native capacity growth worker exited ("+terminal+"). / Nativer Prozess für Wachstumskapazität wurde beendet ("+terminal+").");
      if(ready){
        if(!ending)revoked.abort(error);
      }else if(stop!==undefined)resolve(refusal(stop));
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
          revoked.abort(Error("Native capacity growth stopped ("+notice.stop+"). / Native Wachstumskapazität beendet ("+notice.stop+").",{cause:notice.stop}));
          continue;
        }
        if(validateJsonSchemaSubset(ledger.definitions.GrowthReady,row).length)throw invalidFrame();
        const booking=row as {id:string;megabytes:number};
        if(booking.id!==input.id||booking.megabytes>input.megabytes||booking.megabytes<(input.floorMegabytes||input.megabytes))throw invalidFrame();
        if(child.pid===undefined||!await attest(input,child.pid,booking.megabytes))throw invalidFrame();
        if(ending||closed)continue;
        if(child.exitCode!==null||child.signalCode!==null)throw invalidFrame();
        ready=true;
        clearTimeout(deadline);
        input.signal.removeEventListener("abort",cancel);
        resolve(Object.freeze({granted:true,megabytes:booking.megabytes,release:finish,revoked:revoked.signal}));
      }
    })().catch(fail);
  });
}
