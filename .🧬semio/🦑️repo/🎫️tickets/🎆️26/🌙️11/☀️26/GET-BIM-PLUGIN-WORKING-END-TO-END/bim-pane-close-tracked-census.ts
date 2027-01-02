import type { MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";
type Actions=Readonly<{assertDrained:(child:object,mount:MountTransition,close:MountTransition)=>void}>;
type Patches=Readonly<{assertControlDrained:(child:object,mount:MountTransition,proof:object)=>void}>;
/** 🧾 Seals only the currently tracked action and control-patch drains, not a complete publication census. */
export class PaneCloseTrackedCensus {
 private readonly mount:MountTransition;
 private readonly closing:MountTransition;
 private seal:object|null=null;
 private closed=false;
 constructor(private readonly child:object,mount:MountTransition,close:MountTransition,private readonly control:object,private readonly current:()=>void,private readonly actions:Actions,private readonly patches:Patches){
  if(!child||typeof child!=="object"||!control||typeof control!=="object"||typeof current!=="function"||!mount||!close||mount.type!=="mount"||close.type!=="close"||!Number.isSafeInteger(mount.sequence)||!Number.isSafeInteger(close.sequence)||mount.sequence<1||close.sequence!==mount.sequence+1||mount.session!==close.session||mount.windowId!==close.windowId||mount.kind!==close.kind||mount.incarnation!==close.incarnation)throw Error("pane-close-tracked-invalid");
  this.mount=Object.freeze({...mount});this.closing=Object.freeze({...close});current();
 }
 capture(child:object,control:object):object {
  if(this.closed||child!==this.child||control!==this.control)throw Error("pane-close-tracked-owner");
  try{this.check()}catch(error){if(this.seal)this.closed=true;throw error}
  return this.seal??=Object.freeze({});
 }
 valid(child:object,control:object,seal:object):boolean {
  if(this.closed||child!==this.child||control!==this.control||!this.seal||seal!==this.seal)return false;
  try{this.check();return true}catch{this.closed=true;return false}
 }
 close():void {this.closed=true}
 private check():void {this.current();this.actions.assertDrained(this.child,this.mount,this.closing);this.patches.assertControlDrained(this.child,this.mount,this.control);this.current()}
}
