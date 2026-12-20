import {workerStatusProvisioningPhaseV1, type WorkerStatusActivationPhaseV1} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const grantId = new RegExp(schema.$defs.grant.properties.id.pattern, "u");
const maximumPid = schema.$defs.birth.properties.pid.maximum;
type Birth = Readonly<{pid:number;startMs:number;bootAtMs:number;parentPid:number}>;
type ClientPolicy = "required" | "none" | "headless";
type ClientState = Exclude<ClientPolicy,"required"> | "starting" | "running" | "quit" | "failed" | "missing";
type Grant = Readonly<{
 id:string;operation:string;state:"held"|"quiet"|"lent"|"foreign"|"synthetic"|"stale";retained:boolean;megabytes:number;owner:Birth;
}>;
type Custody = Readonly<{generation:string;grant:Grant;bun:Birth;client:Birth|null}>;
type Answer = Readonly<{generation:string;implementation:string;pid:number;peer:Birth;draining:boolean;clientState:ClientState;clientPid:number|null}>;
type Request = Readonly<{accepted:boolean;generation:string;implementation:string;megabytes:number;client:ClientPolicy}>;
export type ResidentWorkerStatusEvidenceV1 = Readonly<{request:Request;before:Custody|null;after:Custody|null;answer:Answer|null}>;

/** 🔌️ Supplies native ledger and peer facts for the same closed resident command. */
export type ResidentWorkerStatusObservationPortsV1 = Readonly<{
 readCustody(signal:AbortSignal):Promise<Custody|null>;
 readAnswer(signal:AbortSignal):Promise<Answer|null>;
}>;

const positive = (value:number) => Number.isSafeInteger(value) && value > 0;
const validBirth = (birth:Birth) => positive(birth.pid) && birth.pid <= maximumPid
 && positive(birth.bootAtMs) && Number.isSafeInteger(birth.startMs) && birth.startMs >= birth.bootAtMs;
const sameBirth = (a:Birth,b:Birth) => a.pid === b.pid && a.startMs === b.startMs && a.bootAtMs === b.bootAtMs && a.parentPid === b.parentPid;
const directChild = (parent:Birth,child:Birth) => validBirth(child) && child.parentPid === parent.pid && child.pid !== parent.pid
 && child.bootAtMs === parent.bootAtMs && child.startMs >= parent.startMs;

function exactCustody(row:Custody,request:Request):boolean {
 const {grant,bun,client} = row;
 return row.generation === request.generation && grantId.test(grant.id) && grant.operation === "interactive-service"
  && grant.state === "held" && grant.retained && positive(grant.megabytes) && grant.megabytes === request.megabytes
  && validBirth(grant.owner) && directChild(grant.owner,bun)
  && (request.client === "required" ? client !== null && client.pid !== grant.owner.pid && directChild(bun,client) : client === null);
}

function sameCustody(before:Custody,after:Custody):boolean {
 return before.grant.id === after.grant.id && before.grant.megabytes === after.grant.megabytes
  && sameBirth(before.grant.owner,after.grant.owner) && sameBirth(before.bun,after.bun)
  && (before.client === null ? after.client === null : after.client !== null && sameBirth(before.client,after.client));
}

/** 🔏️ Establishes readiness only while the same paid tree surrounds the verified service reply. */
export function residentWorkerStatusPhaseV1({request,before,after,answer}:ResidentWorkerStatusEvidenceV1):WorkerStatusActivationPhaseV1 {
 const provisioned = workerStatusProvisioningPhaseV1(request.accepted);
 if (!request.accepted || !positive(request.megabytes) || !request.generation || !request.implementation
  || before === null || after === null || answer === null
  || !exactCustody(before,request) || !exactCustody(after,request) || !sameCustody(before,after)
  || answer.draining || answer.generation !== request.generation || answer.implementation !== request.implementation
  || answer.pid !== before.bun.pid || !sameBirth(answer.peer,before.bun)) return provisioned;
 return request.client === "required"
  ? answer.clientState === "running" && answer.clientPid === before.client?.pid ? "ready" : provisioned
  : answer.clientState === request.client && answer.clientPid === null ? "ready" : provisioned;
}

/** ⏳️ Bounds a read-only readiness observation without borrowing the resident or provisioner's capacity. */
export async function observeResidentWorkerStatusV1(request:Request,ports:ResidentWorkerStatusObservationPortsV1,
 timeoutMilliseconds:number,signal:AbortSignal):Promise<WorkerStatusActivationPhaseV1>{
 signal.throwIfAborted();
 if (!request.accepted) return "staged";
 if (!positive(timeoutMilliseconds) || timeoutMilliseconds > 2147483647) throw new RangeError("Invalid worker-status observation timeout");
 const end = performance.now() + timeoutMilliseconds, controller = new AbortController();
 const stop = () => controller.abort(signal.reason);
 const timer = setTimeout(() => controller.abort(),timeoutMilliseconds);
 signal.addEventListener("abort",stop,{once:true});
 let stopWait = () => {};
 const elapsed = new Promise<WorkerStatusActivationPhaseV1>((resolve,reject) => {
  const interrupted = () => signal.aborted ? reject(signal.reason) : resolve("pending");
  controller.signal.addEventListener("abort",interrupted,{once:true});
  stopWait = () => controller.signal.removeEventListener("abort",interrupted);
 });
 const expired = () => controller.signal.aborted || performance.now() >= end;
 const read = async ():Promise<WorkerStatusActivationPhaseV1> => {
  try {
   const before = await ports.readCustody(controller.signal);
   if (before === null || expired() || !exactCustody(before,request)) return "pending";
   const answer = await ports.readAnswer(controller.signal);
   if (answer === null || expired()) return "pending";
   const after = await ports.readCustody(controller.signal);
   return expired() ? "pending" : residentWorkerStatusPhaseV1({request,before,after,answer});
  } catch {
   return "pending";
  }
 };
 try {
  const phase = await Promise.race([elapsed,read()]);
  signal.throwIfAborted();
  return expired() ? "pending" : phase;
 } finally {
  clearTimeout(timer);
  signal.removeEventListener("abort",stop);
  stopWait();
 }
}
