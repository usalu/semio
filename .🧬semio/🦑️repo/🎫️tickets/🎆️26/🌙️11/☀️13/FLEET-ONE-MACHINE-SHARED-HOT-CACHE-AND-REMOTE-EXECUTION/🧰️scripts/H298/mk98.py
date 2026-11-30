import hashlib,json,os,sys
R="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
out=sys.argv[1]
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
RE=B+"🌐️remote-execution/"
def src(rel,origin):
    return open(os.path.join(R if origin=="live" else SP+"/"+origin+"/tree",rel),"rb").read()
def sha(data):return hashlib.sha256(data).hexdigest()
files={}
def edit(rel,origin,reps):
    data=src(rel,origin);t=data.decode()
    for a,b,*n in reps:
        c=t.count(a);assert c==(n[0] if n else 1),(rel[-60:],a[:70],c)
        t=t.replace(a,b)
    files[rel]=(sha(data),t)

CAUSES='"gate-draining","gate-not-ready","gate-disk","gate-held"'
edit(B+"🏃️execution/🧬️schema/🌐️remote-execution.json","live",[
 ('            "cooling-down",\n            "failed"\n','            "cooling-down",\n            "gate-draining",\n            "gate-not-ready",\n            "gate-disk",\n            "gate-held",\n            "failed"\n'),
 ('"required": ["admits", "availableMegabytes", "floorMegabytes", "swapOutMegabytesPerSecond", "warden", "background"],','"required": ["admits", "declined", "availableMegabytes", "floorMegabytes", "swapOutMegabytesPerSecond", "warden", "background"],'),
 ('"admits": {"type": "boolean"},\n        "availableMegabytes"','''"admits": {"type": "boolean", "description": "True exactly when `declined` is null."},
        "declined": {
          "description": "Why the machine takes no gate action by everything but memory: the cause class with its numbers, `null` when it takes one. A machine that restarts for new code is `draining`; one whose compiler is gone is `not-ready`; one whose work volume holds no free slot is `disk`. The CPU load never declines a gate action: the memory rule decides it.",
          "oneOf": [
            {"type": "null"},
            {"type": "object", "additionalProperties": false, "required": ["cause"], "properties": {"cause": {"enum": ["draining", "not-ready"]}}},
            {"type": "object", "additionalProperties": false, "required": ["cause", "freeMegabytes", "slots", "concurrency", "oneActionMegabytes"], "properties": {"cause": {"enum": ["disk"]}, "freeMegabytes": {"type": "integer", "minimum": 0}, "slots": {"type": "integer", "minimum": 0}, "concurrency": {"type": "integer", "minimum": 0}, "oneActionMegabytes": {"type": "integer", "minimum": 0}}}
          ]
        },
        "pauses": {"enum": [true], "description": "The warden of the machine answers a request to pause background work."},
        "availableMegabytes"'''),
])

edit(RE+"🌡️load/🔎️why/🟦️.ts","live",[
 ('|"cooling-down"|"failed";','|"cooling-down"|"gate-draining"|"gate-not-ready"|"gate-disk"|"gate-held"|"failed";'),
 (' "failed":{en:"the worker stopped with an error ({detail})"',
  ' "gate-draining":{en:"the machine takes no gate work: it is draining for a restart on new code and takes it again once the new process runs",de:"die Maschine nimmt keine Gate-Arbeit an: sie läuft für einen Neustart mit neuem Code aus und nimmt sie wieder an, sobald der neue Prozess läuft"},\n "gate-not-ready":{en:"the machine takes no gate work: its compiler is gone or has no target",de:"die Maschine nimmt keine Gate-Arbeit an: ihr Compiler fehlt oder hat kein Ziel"},\n "gate-disk":{en:"the machine takes no gate work: {free} MB free disk, {slots} of {concurrency} slots usable, one action needs {oneAction} MB",de:"die Maschine nimmt keine Gate-Arbeit an: {free} MB Platz frei, {slots} von {concurrency} Plätzen nutzbar, eine Aktion braucht {oneAction} MB"},\n "gate-held":{en:"the scheduler holds the machine back from gate work until its next report: it refused a gate action a moment ago ({detail})",de:"der Scheduler hält die Maschine bis zu ihrem nächsten Bericht von Gate-Arbeit zurück: sie hat soeben eine Gate-Aktion abgelehnt ({detail})"},\n "failed":{en:"the worker stopped with an error ({detail})"'),
 ('/** 🔬️ Classifies what a worker or reporter said',
  '''/** 🩺️ Why a machine declines gate work: a cause class a worker reports (`draining`, `not-ready`, `disk` with its numbers; the wire shape `NeedReport.declined` of the schema) or the hold the scheduler puts on it after a refusal (`held`, until the next report). */
export type RemoteExecutionGateDeclineV1=Readonly<{cause:"draining"|"not-ready"}>|Readonly<{cause:"disk";freeMegabytes:number;slots:number;concurrency:number;oneActionMegabytes:number}>|Readonly<{cause:"held";reason:string}>;

/** 🩺️ The reason, with its numbers in English and German, for a machine that declines gate work.
 * @see ../🧮️need/🟦️.ts */
export function remoteExecutionGateWhyV1(decline:RemoteExecutionGateDeclineV1):RemoteExecutionWorkerWhyV1{
 if(decline.cause==="disk")return remoteExecutionWorkerWhyV1("gate-disk","",{free:decline.freeMegabytes,slots:decline.slots,concurrency:decline.concurrency,oneAction:decline.oneActionMegabytes});
 return decline.cause==="held"?remoteExecutionWorkerWhyV1("gate-held",decline.reason):remoteExecutionWorkerWhyV1(decline.cause==="draining"?"gate-draining":"gate-not-ready");
}

/** 🔬️ Classifies what a worker or reporter said'''),
])

NEED=B+"🌐️remote-execution/🌡️load/🧮️need/🟦️.ts"
edit(NEED.replace(B,B),"H285/stage-pause",[
 ('import needSchema from "./🧬️schema/🔣️.json";','import needSchema from "./🧬️schema/🔣️.json";\nimport type {RemoteExecutionGateDeclineV1} from "../🔎️why/🟦️.ts";'),
 ('/** 📡️ What a machine tells about itself for the need rule, in its load report: whether it takes a gate action by everything but memory (`admits`: ready, disk, load, not draining),',
  '''/** 🩺️ The cause class of a machine that takes no gate action by everything but memory, as it reports it (a worker never reports `held`, the scheduler's own hold). */
export type RemoteExecutionNeedDeclineV1=Exclude<RemoteExecutionGateDeclineV1,Readonly<{cause:"held"}>>;

/** 🩺️ Whether a machine takes a gate action by everything but memory and, when it does not, the first cause by the order draining, not ready, disk (its work volume holds no free slot for one more action). The CPU load is no cause: a gate action is small and the memory rule judges it. Pure.
 * @see ../../🧪️tests/🩺️need-decline/🐍️.py */
export function decideRemoteExecutionNeedDeclineV1(facts:Readonly<{draining:boolean;ready:boolean;running:number;disk?:Readonly<{freeBytes:number|undefined;slots:number;concurrency:number;oneActionBytes:number}>}>):RemoteExecutionNeedDeclineV1|null{
 if(facts.draining)return {cause:"draining"};
 if(!facts.ready)return {cause:"not-ready"};
 const disk=facts.disk;
 return disk!==undefined&&facts.running>=disk.slots?{cause:"disk",freeMegabytes:Math.round((disk.freeBytes??0)/2**20),slots:disk.slots,concurrency:disk.concurrency,oneActionMegabytes:Math.round(disk.oneActionBytes/2**20)}:null;
}

/** 📡️ What a machine tells about itself for the need rule, in its load report: whether it takes a gate action by everything but memory (`admits`: ready, disk, not draining) and, when it does not, why (`declined`),'''),
 ('export type RemoteExecutionNeedReportV1=Readonly<{admits:boolean;availableMegabytes','export type RemoteExecutionNeedReportV1=Readonly<{admits:boolean;declined:RemoteExecutionNeedDeclineV1|null;availableMegabytes'),
 ('export function remoteExecutionNeedReportV1(facts:Readonly<{admits:boolean;','export function remoteExecutionNeedReportV1(facts:Readonly<{declined:RemoteExecutionNeedDeclineV1|null;'),
 (' return {admits:facts.admits,availableMegabytes',' return {admits:facts.declined===null,declined:facts.declined,availableMegabytes'),
])

AG=RE+"🛰️agent/🟦️.ts"
edit(AG,"H285/stage-pause",[
 ('import {decideRemoteExecutionNeedV1,','import {decideRemoteExecutionNeedDeclineV1,decideRemoteExecutionNeedV1,'),
 ('const needReport=(current:RemoteExecutionHostViewV1,admits:boolean)=>{const warden=wardenState();return remoteExecutionNeedReportV1({admits,','const needReport=(current:RemoteExecutionHostViewV1,declined:RemoteExecutionNeedDeclineV1|null)=>{const warden=wardenState();return remoteExecutionNeedReportV1({declined,'),
 ('type RemoteExecutionNeedClassV1,','type RemoteExecutionNeedClassV1,type RemoteExecutionNeedDeclineV1,'),
 ('needReport(current,true)','needReport(current,null)',2),
 ('  const measure=()=>options.disk===undefined?undefined:remoteExecutionDiskSlotsV1({freeBytes:(options.freeBytes??(()=>remoteExecutionFreeBytesV1(options.directory)))(),hostFreeBytes:(options.hostFreeBytes??(()=>remoteExecutionFreeBytesV1(options.root)))(),concurrency:options.concurrency,disk:options.disk});\n',''),
 (' const admit=async(running:number,unit:RemoteExecutionUnitAskV1):Promise<RemoteExecutionAdmissionV1>=>{',
  ' const measure=()=>options.disk===undefined?undefined:remoteExecutionDiskSlotsV1({freeBytes:(options.freeBytes??(()=>remoteExecutionFreeBytesV1(options.directory)))(),hostFreeBytes:(options.hostFreeBytes??(()=>remoteExecutionFreeBytesV1(options.root)))(),concurrency:options.concurrency,disk:options.disk});\n const declineNow=():RemoteExecutionNeedDeclineV1|null=>decideRemoteExecutionNeedDeclineV1({draining,ready:options.ready===undefined||options.ready(),running:state.running,disk:(space=>space===undefined?undefined:{...space,concurrency:options.concurrency})(measure())});\n const admit=async(running:number,unit:RemoteExecutionUnitAskV1):Promise<RemoteExecutionAdmissionV1>=>{'),
 ('  if(remoteExecutionLoadSaturatedV1(current.host))return {admit:false,reason:"load"};\n  handoff.drop();','  handoff.drop();'),
 ('const current=await view(),admits=!draining&&(options.ready===undefined||options.ready())&&diskWhy===undefined&&!remoteExecutionLoadSaturatedV1(current.host);','const current=await view(),declined=declineNow();'),
 ('need:needReport(current,admits)','need:needReport(current,declined)'),
])

PL=RE+"🗓️scheduler/⚖️placement/🟦️.ts"
edit(PL,"H285/stage-pause",[
 ('import type {RemoteExecutionLoadReportV1} from "../../🌡️load/🟦️.ts";','import type {RemoteExecutionLoadReportV1} from "../../🌡️load/🟦️.ts";\nimport {remoteExecutionGateWhyV1,type RemoteExecutionGateDeclineV1,type RemoteExecutionWorkerWhyV1} from "../../🌡️load/🔎️why/🟦️.ts";'),
 ('offloadedOut:number;refused:number};\n\n/** 🧮️ The live table','offloadedOut:number;refused:number;gateHeld?:string};\n\n/** 🧮️ The live table'),
 (' refuseGate(origin:string):void{\n  const entry=this.entries.get(origin);\n  if(entry?.report.need!==undefined)this.entries.set(origin,{...entry,report:{...entry.report,need:{...entry.report.need,admits:false}}});\n }',
  ' refuseGate(origin:string,reason:string):void{\n  const entry=this.entries.get(origin);\n  if(entry?.report.need!==undefined)this.entries.set(origin,{...entry,gateHeld:reason});\n }'),
 (' if(report===undefined||need===undefined||!need.admits)return undefined;',' if(report===undefined||need===undefined||!need.admits||entry?.gateHeld!==undefined)return undefined;'),
 ('/** 🗣️️ Why a machine is no candidate for a gate action:','''/** 🩺️ Why a machine takes no gate action by everything but memory: the cause its last report names, or the hold the scheduler put on it after a refusal (until its next report); `undefined` when it takes one or reports no need. */
export function placementGateDeclineV1(entry:RemoteExecutionLoadEntryV1|undefined):RemoteExecutionGateDeclineV1|undefined{
 if(entry?.gateHeld!==undefined)return {cause:"held",reason:entry.gateHeld};
 return entry?.report.need?.declined??undefined;
}

/** 🩺️ The worker state of a machine's row with the reason it declines gate work in place of the bare `no-headroom` (a more specific reason of the worker stays). */
export function placementGatedWorkerV1<Worker extends object>(worker:Worker,entry:RemoteExecutionLoadEntryV1|undefined):Worker{
 const decline=placementGateDeclineV1(entry),current=(worker as Readonly<{why?:RemoteExecutionWorkerWhyV1}>).why;
 return decline===undefined||(current!==undefined&&current.code!=="no-headroom")?worker:{...worker,why:remoteExecutionGateWhyV1(decline)};
}

/** 🗣️️ Why a machine is no candidate for a gate action:'''),
 (' if(verdict===undefined)return entry?.report.need===undefined?"no report of the need / kein Bericht des Bedarfs":"not ready for gate work / nicht bereit für Gate-Arbeit";',
  ' if(verdict===undefined){\n  const decline=placementGateDeclineV1(entry);\n  if(decline===undefined)return "no report of the need / kein Bericht des Bedarfs";\n  const why=remoteExecutionGateWhyV1(decline);\n  return `${why.en} / ${why.de}`;\n }'),
])

edit(RE+"🗓️scheduler/🟦️.ts","H282/stage-A",[
 ('placementNeedWhyV1,','placementGatedWorkerV1,placementNeedWhyV1,'),
 ('if(momentary)this.load.refuseGate(worker.registration.origin);','if(momentary)this.load.refuseGate(worker.registration.origin,cause);'),
 ('worker:claim!==undefined&&claim.idle&&!claim.claimable&&cooling.length>0?{...state,why:remoteExecutionWorkerWhyV1("cooling-down",cooling.map(row=>`${row.cause} ${row.secondsLeft}s, ${row.streak} in a row, ${row.scope}`).join("; "))}:state,','worker:placementGatedWorkerV1(claim!==undefined&&claim.idle&&!claim.claimable&&cooling.length>0?{...state,why:remoteExecutionWorkerWhyV1("cooling-down",cooling.map(row=>`${row.cause} ${row.secondsLeft}s, ${row.streak} in a row, ${row.scope}`).join("; "))}:state,entry),'),
])
edit(RE+"🧪️tests/🧮️need-admission/🟦️.ts","H285/stage-pause",[
 ('const base={admits:true,','const base={declined:null,',2),
 ('need:{admits,availableMegabytes','need:{admits,declined:admits?null:{cause:"not-ready" as const},availableMegabytes'),
 ('table.refuseGate("m03");','table.refuseGate("m03","memory");'),
])
edit(RE+"🧪️tests/⏸️yield/🟦️.ts","H285/stage-pause",[('remoteExecutionNeedReportV1({admits:true,','remoteExecutionNeedReportV1({declined:null,')])
edit(RE+"🧪️tests/🧮️need-placement/🟦️.ts","H282/stage-A",[('need:{admits:true,','need:{admits:true,declined:null,')])
edit(RE+"🚀️offload/🔬️checkout-test/🧪️tests/🌐️scheduler/🟦️.ts","H282/stage-A",[('need:{admits:true,','need:{admits:true,declined:null,')])

import shutil
extra=sys.argv[2] if len(sys.argv)>2 else None
for rel,(base,text) in files.items():
    p=os.path.join(out,"tree",rel);os.makedirs(os.path.dirname(p),exist_ok=True);open(p,"w").write(text)
bases={rel:b for rel,(b,_) in files.items()}
new=[]
if extra:
    for root,_,names in os.walk(extra):
        for n in names:
            full=os.path.join(root,n);rel=os.path.relpath(full,extra);p=os.path.join(out,"tree",rel);os.makedirs(os.path.dirname(p),exist_ok=True);shutil.copyfile(full,p);new.append(rel)
json.dump({"version":1,"id":"stage-decline","lane":"H298","title":"A machine that takes no gate work says why: the cause class with its numbers on the wire, in the placement text and in fleet status; CPU load no longer declines a gate action","bases":bases,"deletes":[],"after":["stage-A","stage-pause"]},open(os.path.join(out,"stage.json"),"w"),ensure_ascii=False,indent=1)
print(len(bases),"bases",len(new),"new")
