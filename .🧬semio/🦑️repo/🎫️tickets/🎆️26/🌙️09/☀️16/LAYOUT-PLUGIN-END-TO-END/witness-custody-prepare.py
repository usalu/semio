from pathlib import Path

base = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation')
changes = {}

def replace(path, old, new):
    text = changes.get(path, path.read_text())
    if text.count(old) != 1:
        raise RuntimeError(f'{path}: expected exactly one matching source segment')
    changes[path] = text.replace(old, new)

receiver = base / '📥️commit-witness/🟦️.ts'
replace(receiver,
    'constructor(private readonly capacity=8,private readonly timeoutMs=30000){',
    'constructor(private readonly capacity=8,private readonly timeoutMs=30000,private readonly wake:(owner:BrowserActorActionOwnerV1,child:object)=>void=()=>{}){')
replace(receiver,
    ' start(raw:BrowserActorActionResultV1',
    ' bindStarted(owner:BrowserActorActionOwnerV1,child:object,raw:unknown):boolean{const e=this.entries.get(owner.actionSequence);if(!e||!e.issued||e.child!==child||!browserActorActionOwnerMatchesV1(e.request,owner))return false;let birth:BrowserActorOperationStartV1;try{birth=parseBrowserActorOperationStartV1(raw);}catch{return false;}if(e.started)return e.started.operationId===birth.operationId&&e.started.generation===birth.generation;e.started={...birth};if(e.cancelled)this.wake(e.request,e.child);return true;}\n start(raw:BrowserActorActionResultV1')
replace(receiver,
    '||e.child!==child||e.started||!browserActorActionOwnerMatchesV1(e.request,result))return false;if(result.outcome',
    '||e.child!==child||!browserActorActionOwnerMatchesV1(e.request,result))return false;if(e.started)return result.outcome===\"guest-applied\"&&!!result.started&&e.started.operationId===result.started.operationId&&e.started.generation===result.started.generation;if(result.outcome')
replace(receiver,
    'clearTimeout(e.timer);e.cancelled=true;}',
    'clearTimeout(e.timer);if(!e.cancelled){e.cancelled=true;this.wake(e.request,e.child);}}')

session = base / '🗃️state/🟦️.ts'
replace(session,
    '  private witnesses: WorkerWitnessReceiversV1 | null = null;',
    '  private witnesses: WorkerWitnessReceiversV1 | null = null;\n  private witnessWake:(owner:import(\"@semio-tech/framework/browser-bundle/action-handoff\").BrowserActorActionOwnerV1,child:object)=>void=()=>{};\n  setWitnessRetirementWake(wake:typeof this.witnessWake):void{this.witnessWake=wake;}')
replace(session,
    'return this.witnesses ??= new WorkerWitnessReceiversV1();',
    'return this.witnesses ??= new WorkerWitnessReceiversV1(8,30000,(owner,child)=>this.witnessWake(owner,child));')

dispatch = base / '🎯️action-dispatch/🟦️.ts'
replace(dispatch,
    '        let mutationCount = 0;\n        if (intent !== null) {',
    '        const drive = async (turn:Parameters<ReservationHub[\"patches\"][\"driveTurnResult\"]>[0]) => {try{return await this.hub.patches.driveTurnResult(turn,child,()=>this.hub.backbone.assertDocumentOwnerCurrent(),publication);}finally{if(witness.value&&publication.started&&!witness.value.bindStarted(request,child,publication.started))throw new Error(\"action-witness-owner-mismatch\");}};\n        let mutationCount = 0;\n        if (intent !== null) {')
text = changes[dispatch]
old = 'this.hub.patches.driveTurnResult(result, child, () => this.hub.backbone.assertDocumentOwnerCurrent(), publication)'
if text.count(old) != 3:
    raise RuntimeError(f'{dispatch}: expected three guest publication calls')
changes[dispatch] = text.replace(old, 'drive(result)')

wiring = base / '🟦️.ts'
replace(wiring,
    'import { ReservationWitnessControlTransport }',
    'import { WitnessRetirementScheduler } from \"./📥️commit-witness/🛑️scheduler/🟦️.ts\";\nimport { ReservationWitnessControlTransport }')
replace(wiring,
    '    this.links = new ReservationLinkedReads(this);',
    '    this.links = new ReservationLinkedReads(this);\n    const scheduler=new WitnessRetirementScheduler(session, this.witnessTransport);\n    session.setWitnessRetirementWake((owner,child)=>scheduler.wake(owner,child));')

scheduler = base / '📥️commit-witness/🛑️scheduler/🟦️.ts'
if scheduler.exists():
    raise RuntimeError(f'{scheduler}: refusing to replace an existing owner')
changes[scheduler] = '''import type {BrowserActorActionOwnerV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import type {DocumentBrowserActorChild} from "../../../🧩️actor-wire-helpers/🟦️.ts";
import type {ReservationSession} from "../../🗃️state/🟦️.ts";
import type {ReservationWitnessControlTransport} from "../🛑️transport/🟦️.ts";
type Job={owner:BrowserActorActionOwnerV1;child:DocumentBrowserActorChild;phase:"request"|"poll"|"ack";attempts:number;parked:boolean};
/** 🛑️ Schedules bounded exact abandonment crossings outside the active actor turn. */
export class WitnessRetirementScheduler {
 private readonly jobs=new Map<number,Job>();private timer:ReturnType<typeof setTimeout>|null=null;private busy=false;private closed=false;
 constructor(private readonly session:ReservationSession,private readonly transport:ReservationWitnessControlTransport){session.abort.signal.addEventListener("abort",()=>{this.closed=true;if(this.timer!==null)clearTimeout(this.timer);this.jobs.clear();},{once:true});}
 wake(owner:BrowserActorActionOwnerV1,child:object):void{if(this.closed||this.session.child!==child||!this.session.witnessRetirementIdentity(owner,child))return;const old=this.jobs.get(owner.actionSequence);if(old){if(old.child!==child)return;old.attempts=0;old.parked=false;}else{if(this.jobs.size>=8)return;this.jobs.set(owner.actionSequence,{owner:structuredClone(owner),child:child as DocumentBrowserActorChild,phase:"request",attempts:0,parked:false});}this.schedule();}
 private schedule():void{if(this.closed||this.busy||this.timer!==null||![...this.jobs.values()].some(job=>!job.parked))return;this.timer=setTimeout(()=>{this.timer=null;void this.turn();},0);}
 private async turn():Promise<void>{if(this.closed||this.busy)return;const row=[...this.jobs.entries()].find(([,job])=>!job.parked);if(!row)return;const [key,job]=row;this.jobs.delete(key);this.jobs.set(key,job);this.busy=true;try{if(!this.session.witnessRetirementIdentity(job.owner,job.child)){this.jobs.delete(key);return;}const outcome=await this.transport.step(job.owner,job.child,job.phase);if(this.closed)return;if(outcome?.status==="acknowledged"&&job.phase==="ack"){this.jobs.delete(key);try{await this.transport.release(job.child);}catch{}return;}if(outcome?.status==="rejected"){job.parked=true;return;}if(outcome?.status==="pending"&&job.phase==="request")job.phase="poll";else if(outcome?.status==="ready"&&job.phase==="poll")job.phase="ack";job.attempts++;if(job.attempts>=16)job.parked=true;}catch{job.parked=true;}finally{this.busy=false;this.schedule();}}
}
'''

if __name__ == '__main__':
    import sys
    if sys.argv[1:] != ['--apply']:
        print(f'Checked {len(changes)} narrow transformations; pass --apply after the source cuts seal.')
    else:
        for path, text in changes.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        print(f'Applied {len(changes)} narrow transformations.')
