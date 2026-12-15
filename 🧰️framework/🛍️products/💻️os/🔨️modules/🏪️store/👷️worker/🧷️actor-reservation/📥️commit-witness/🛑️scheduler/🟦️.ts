import type {BrowserActorActionOwnerV1} from "@semio-tech/framework/browser-bundle/action-handoff";
import type {DocumentBrowserActorChild} from "../../../🧩️actor-wire-helpers/🟦️.ts";
import type {ReservationSession} from "../../🗃️state/🟦️.ts";
import type {ReservationWitnessControlTransport} from "../🛑️transport/🟦️.ts";
type Job={owner:BrowserActorActionOwnerV1;child:DocumentBrowserActorChild;phase:"request"|"poll"|"ack";attempts:number;parked:boolean};
/** 🛑️ Schedules bounded exact abandonment crossings outside the active actor turn. */
export class WitnessRetirementScheduler {
 private readonly jobs=new Map<number,Job>();private timer:ReturnType<typeof setTimeout>|null=null;private busy=false;private closed=false;
 private readonly session:ReservationSession;private readonly transport:ReservationWitnessControlTransport;
 constructor(session:ReservationSession,transport:ReservationWitnessControlTransport){this.session=session;this.transport=transport;session.abort.signal.addEventListener("abort",()=>{this.closed=true;if(this.timer!==null)clearTimeout(this.timer);this.jobs.clear();},{once:true});}
 wake(owner:BrowserActorActionOwnerV1,child:object):void{if(this.closed||this.session.child!==child||!this.session.witnessRetirementIdentity(owner,child))return;const old=this.jobs.get(owner.actionSequence);if(old){if(old.child!==child)return;old.attempts=0;old.parked=false;}else{if(this.jobs.size>=8)return;this.jobs.set(owner.actionSequence,{owner:structuredClone(owner),child:child as DocumentBrowserActorChild,phase:"request",attempts:0,parked:false});}this.schedule();}
 private schedule():void{if(this.closed||this.busy||this.timer!==null||![...this.jobs.values()].some(job=>!job.parked))return;this.timer=setTimeout(()=>{this.timer=null;void this.turn();},0);}
 private async turn():Promise<void>{if(this.closed||this.busy)return;const row=[...this.jobs.entries()].find(([,job])=>!job.parked);if(!row)return;const [key,job]=row;this.jobs.delete(key);this.jobs.set(key,job);this.busy=true;try{if(!this.session.witnessRetirementIdentity(job.owner,job.child)){this.jobs.delete(key);return;}const outcome=await this.transport.step(job.owner,job.child,job.phase);if(this.closed)return;if(outcome?.status==="acknowledged"&&job.phase==="ack"){this.jobs.delete(key);try{await this.transport.release(job.child);}catch{}return;}if(outcome?.status==="rejected"){job.parked=true;return;}if(outcome?.status==="pending"&&job.phase==="request")job.phase="poll";else if(outcome?.status==="ready"&&job.phase==="poll")job.phase="ack";job.attempts++;if(job.attempts>=16)job.parked=true;}catch{job.parked=true;}finally{this.busy=false;this.schedule();}}
}
