import {errorTextV1,isRepoErrorOfV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {BUILD_TEXTS_V1} from "../../../📖️texts/🟦️.ts";
import sandboxSchema from "../../🔒️sandbox/🧬️schema/🔣️.json" with {type:"json"};

/** 🔎️ Why the build worker of a machine is not working: a closed code, the same sentence in English and German. */
export type RemoteExecutionWorkerWhyCodeV1="starting"|"no-scheduler"|"scheduler-unreachable"|"identity-unregistered"|"no-toolchain"|"provisioning"|"partition-detached"|"sandbox-unavailable"|"disk-full"|"policy-off"|"not-registered"|"no-headroom"|"cooling-down"|"failed";

/** 🗣️ A reason a worker is absent, as a machine reports it to the scheduler (`WorkerWhy` of the schema). */
export type RemoteExecutionWorkerWhyV1=Readonly<{code:RemoteExecutionWorkerWhyCodeV1;en:string;de:string}>;

const TEXTS:Readonly<Record<RemoteExecutionWorkerWhyCodeV1,Readonly<{en:string;de:string}>>>=Object.freeze({
 "starting":{en:"the worker is starting",de:"der Worker startet"},
 "no-scheduler":{en:"the fleet facts name no scheduler yet",de:"die Flottenangaben nennen noch keinen Scheduler"},
 "scheduler-unreachable":{en:"the scheduler is not reachable ({detail})",de:"der Scheduler ist nicht erreichbar ({detail})"},
 "identity-unregistered":{en:"the signed worker identity of this machine is not accepted ({detail}): its worker key is not registered or pinned, or its clock is off",de:"die signierte Worker-Identität dieser Maschine wird nicht angenommen ({detail}): ihr Worker-Schlüssel ist nicht registriert oder festgeschrieben, oder ihre Uhr geht falsch"},
 "no-toolchain":{en:"the pinned Rust toolchain is not installed and could not be provisioned ({detail})",de:"die festgeschriebene Rust-Toolchain ist nicht installiert und konnte nicht bereitgestellt werden ({detail})"},
 "provisioning":{en:"the pinned Rust toolchain is being provisioned ({detail})",de:"die festgeschriebene Rust-Toolchain wird bereitgestellt ({detail})"},
 "partition-detached":{en:"the cache partition of the worker home is not attached yet ({detail})",de:"die Cache-Partition des Worker-Zuhauses ist noch nicht angehängt ({detail})"},
 "sandbox-unavailable":{en:"no confining sandbox on this host while the policy requires one ({detail})",de:"keine einschränkende Sandbox auf diesem Rechner, obwohl die Richtlinie eine verlangt ({detail})"},
 "disk-full":{en:"too little free disk space for the worker: {free} GiB free on {path}, {slots} of {concurrency} slots usable, one action needs {oneAction} GiB",de:"zu wenig freier Speicherplatz für den Worker: {free} GiB frei auf {path}, {slots} von {concurrency} Plätzen nutzbar, eine Aktion braucht {oneAction} GiB"},
 "policy-off":{en:"the worker policy runs no actions (worker.actions is none)",de:"die Worker-Richtlinie führt keine Aktionen aus (worker.actions ist none)"},
 "not-registered":{en:"the machine reports its load but its worker is not registered with this scheduler (not yet, or since the scheduler restarted)",de:"die Maschine meldet ihre Last, aber ihr Worker ist bei diesem Scheduler nicht angemeldet (noch nicht, oder seit dem Neustart des Schedulers)"},
 "no-headroom":{en:"the machine has no headroom for one more action ({detail})",de:"die Maschine hat keinen Spielraum für eine weitere Aktion ({detail})"},
 "cooling-down":{en:"the worker is ready but the scheduler holds it back after refusals ({detail})",de:"der Worker ist bereit, aber der Scheduler hält ihn nach Ablehnungen zurück ({detail})"},
 "failed":{en:"the worker stopped with an error ({detail})",de:"der Worker ist mit einem Fehler beendet worden ({detail})"},
});

/** 🧾️ Builds the reason for a code; `detail` (bounded to 160 characters, one line) fills the `{detail}` placeholder of the sentences that have one and `fields` the named placeholders of the others (a missing one reads `?`). */
export function remoteExecutionWorkerWhyV1(code:RemoteExecutionWorkerWhyCodeV1,detail:string="",fields:Readonly<Record<string,string|number>>={}):RemoteExecutionWorkerWhyV1{
 const text=TEXTS[code],clean=detail.replace(/\s+/gu," ").trim().slice(0,160),fill=(sentence:string):string=>sentence.replace(" ({detail})",clean===""?"":` (${clean})`).replace("{detail}",clean).replace(/\{(\w+)\}/gu,(_,name:string)=>String(fields[name]??"?").replace(/\s+/gu," ").slice(0,80));
 return Object.freeze({code,en:fill(text.en),de:fill(text.de)});
}

/** 🔒️ Why a worker stays out while its own sandbox does not work: the probe was refused, gave no answer in time, or the sandbox did not start for a unit; the code of a missing sandbox with sentences of its own. */
export function remoteExecutionSandboxWhyV1(kind:"refused"|"slow"|"lost",detail:string,seconds:number=0):RemoteExecutionWorkerWhyV1{
 const clean=detail.replace(/\s+/gu," ").trim().slice(0,160),fill=(sentence:string):string=>sentence.replace("{detail}",()=>clean).replace("{seconds}",String(seconds)),text=sandboxSchema.texts[kind];
 return Object.freeze({code:"sandbox-unavailable",en:fill(text.en),de:fill(text.de)});
}

/** 🏛️ Why the coordinator has no worker: its policy runs no actions there, as a `policy-off` reason with its own sentence.
 * @see ../🧬️schema/🔣️.json */
export const remoteExecutionCoordinatorWhyV1=():RemoteExecutionWorkerWhyV1=>Object.freeze({code:"policy-off",en:"the coordinator executes nothing for other machines, so it registers no worker",de:"der Koordinator führt nichts für andere Rechner aus und meldet deshalb keinen Worker an"});

/** 🔬️ Classifies what a worker said in plain text when it could not reach the scheduler: a refusal of the signature (HTTP 401 or 403), a connection that failed, or anything else. A catalog refusal has no such text; {@link remoteExecutionWorkerWhyOfErrorV1} reads its key. */
export function remoteExecutionWorkerWhyOfMessageV1(message:string):RemoteExecutionWorkerWhyV1{
 if(/answered (401|403)\b/u.test(message))return remoteExecutionWorkerWhyV1("identity-unregistered",message);
 if(/Unable to connect|socket|timed out|timeout|ECONN|ENOTFOUND|EHOSTUNREACH|fetch failed|reconnect/iu.test(message))return remoteExecutionWorkerWhyV1("scheduler-unreachable",message);
 return remoteExecutionWorkerWhyV1("failed",message);
}

/** 🔭️ Classifies a failure of a worker or of its reporter by what it is: a refusal is read by its catalog key (the sandbox strategy or the confinement the host lacks is `sandbox-unavailable`, the scheduler's 401 or 403 answer is `identity-unregistered`), any other failure by its text as {@link remoteExecutionWorkerWhyOfMessageV1} does. */
export function remoteExecutionWorkerWhyOfErrorV1(error:unknown):RemoteExecutionWorkerWhyV1{
 const text=errorTextV1(error,"en");
 if(isRepoErrorOfV1(error,BUILD_TEXTS_V1,"remote-execution.sandbox-strategy-not-available-on-this-host","remote-execution.confinement-required-but-this-host-has-no"))return remoteExecutionWorkerWhyV1("sandbox-unavailable",text);
 if(isRepoErrorOfV1(error,BUILD_TEXTS_V1,"remote-execution.scheduler-answered"))return remoteExecutionWorkerWhyV1([401,403].includes(Number(error.values.status))?"identity-unregistered":"failed",text);
 return remoteExecutionWorkerWhyOfMessageV1(text);
}
