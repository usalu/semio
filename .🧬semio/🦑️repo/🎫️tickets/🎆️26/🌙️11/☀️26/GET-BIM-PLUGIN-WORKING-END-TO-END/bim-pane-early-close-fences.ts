import type { MountReceiver, MountTransition } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";
type Entry = { mount:MountTransition; close:MountTransition; promise:Promise<void> | null };
const same=(a:MountTransition,b:MountTransition)=>a.session===b.session&&a.sequence===b.sequence&&a.type===b.type&&a.windowId===b.windowId&&a.kind===b.kind&&a.incarnation===b.incarnation;
/** 🧷 Holds the exact pending close fence before any publication drain awaits. */
export class PaneEarlyCloseFences {
 private readonly entries=new Map<string,Entry>();
 constructor(private readonly child:object,private readonly receiver:MountReceiver,private readonly current:()=>void,private readonly fence:(mount:MountTransition)=>Promise<void>,private readonly limit=4096){}
 admit(child:object,mount:MountTransition,close:MountTransition):void {
  this.check(child,mount,close);
  const old=this.entries.get(mount.windowId);
  if(old){if(!same(old.mount,mount)||!same(old.close,close))throw Error("pane-close-fence-conflict");return}
  if(this.entries.size>=this.limit)throw Error("pane-close-fence-capacity");
  const entry:Entry={mount:Object.freeze({...mount}),close:Object.freeze({...close}),promise:null};this.entries.set(mount.windowId,entry);
  try {const promise=this.fence(entry.mount);entry.promise=promise;promise.catch(()=>{})} catch(error){entry.promise=Promise.reject(error);entry.promise.catch(()=>{});throw error}
 }
 assert(child:object,mount:MountTransition):void {
  const entry=this.entries.get(mount.windowId);if(!entry||!same(entry.mount,mount))throw Error("pane-close-fence-unavailable");
  this.check(child,entry.mount,entry.close);
 }
 async wait(child:object,mount:MountTransition,close:MountTransition):Promise<void> {
  const entry=this.entries.get(mount.windowId);if(!entry||!same(entry.mount,mount)||!same(entry.close,close)||!entry.promise)throw Error("pane-close-fence-unavailable");
  this.check(child,entry.mount,entry.close);await entry.promise;this.check(child,entry.mount,entry.close);
 }
 private check(child:object,mount:MountTransition,close:MountTransition):void {
  if(child!==this.child||mount.type!=="mount"||close.type!=="close"||mount.windowId!==close.windowId||mount.kind!==close.kind||mount.session!==close.session||mount.incarnation!==close.incarnation||!Number.isSafeInteger(close.sequence)||close.sequence!==mount.sequence+1)throw Error("pane-close-fence-owner");
  this.current();if(!this.receiver.hasPendingTransition(mount,close))throw Error("pane-close-fence-not-pending");
 }
}
