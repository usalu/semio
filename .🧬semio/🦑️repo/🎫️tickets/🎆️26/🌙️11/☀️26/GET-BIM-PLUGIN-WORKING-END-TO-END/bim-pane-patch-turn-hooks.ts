import type { PanePatchDrain } from "../🗃️state/pane-patch-drain.ts";

/** 🧵 Binds all offers and guest feedback to one pre-captured Worker turn. */
export class PanePatchTurnHooks {
 private readonly token:object;
 private readonly feedback=new WeakMap<object,object>();
 private settled=false;
 constructor(private readonly drain:PanePatchDrain,private readonly child:object){this.token=drain.begin(child)}
 pollStarting():void {this.settled=false}
 offer(value:unknown):object {return this.drain.beforeOffer(this.child,this.token,value)}
 result(ticket:object,value:unknown):void {if(!this.drain.browserResult(this.child,this.token,ticket,value))throw Error("pane-patch-result-mismatch")}
 queue(ticket:object,events:readonly unknown[]):void {for(const event of events){if(!event||typeof event!=="object")throw Error("pane-patch-feedback-invalid");this.feedback.set(event,ticket)}}
 delivered(events:readonly unknown[]):void {for(const event of events){if(!event||typeof event!=="object")continue;const ticket=this.feedback.get(event);if(ticket){if(!this.drain.guestFeedback(this.child,this.token,ticket,event))throw Error("pane-patch-feedback-mismatch");this.feedback.delete(event)}}}
 complete():void {this.settled=true}
 finish(success:boolean):boolean {return this.drain.finish(this.child,this.token,success&&this.settled)}
}
