import { parseMountPaintChallengeV1, type MountTransition, type MountPaintChallengeV1, type MountPaintChallengeAckV1, type MountPaintChallengeConfirmedV1 } from "../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";

export type ChallengeRetryTimer = Readonly<{set:(fn:()=>void,ms:number)=>unknown;clear:(id:unknown)=>void}>;
export type ChallengeRetryEnd = Readonly<{token:object;challenge:MountPaintChallengeV1;acknowledged:boolean;reason:"exhausted"|"retired"|"discarded"|"closed"}>;
type Port = Readonly<{acknowledge:(ack:MountPaintChallengeAckV1)=>MountPaintChallengeConfirmedV1|null}>;
type Entry = {token:object; serialized:string; attempts:number; acknowledged:boolean; timer?:unknown};
const systemTimer:ChallengeRetryTimer={set:(fn,ms)=>setTimeout(fn,ms),clear:id=>clearTimeout(id as ReturnType<typeof setTimeout>)};
const sameMount=(a:MountTransition,b:MountTransition)=>a.session===b.session&&a.sequence===b.sequence&&a.type===b.type&&a.windowId===b.windowId&&a.kind===b.kind&&a.incarnation===b.incarnation;
const clone=(entry:Entry):MountPaintChallengeV1=>JSON.parse(entry.serialized);

/** 🔁 Reoffers one exact challenge on a bounded timer while its pane and refresh remain current. */
export class MountChallengeReoffers {
  private readonly entries=new Map<string,Entry>();
  private readonly spent=new WeakSet<object>();
  private closed=false;
  constructor(private readonly child:object,private readonly current:(child:object,token:object,challenge:MountPaintChallengeV1)=>boolean,private readonly authority:Port,private readonly send:(challenge:MountPaintChallengeV1)=>void,private readonly ended:(end:ChallengeRetryEnd)=>void,private readonly timer:ChallengeRetryTimer=systemTimer,private readonly maximum=8,private readonly intervalMs=250,private readonly limit=4096){
    if(!child||!Number.isSafeInteger(maximum)||maximum<1||maximum>16||!Number.isSafeInteger(intervalMs)||intervalMs<10||intervalMs>5000||!Number.isSafeInteger(limit)||limit<1||limit>4096)throw Error("challenge-reoffer-invalid-capacity");
  }
  start(child:object,token:object,raw:unknown):boolean {
    if(this.closed||child!==this.child||!token||typeof token!=="object"||this.spent.has(token))return false;
    let challenge:MountPaintChallengeV1;
    try{challenge=parseMountPaintChallengeV1(raw,"browser-actor-mount-paint-challenge")}catch{return false}
    if(!this.isCurrent(token,challenge))return false;
    const serialized=JSON.stringify(challenge),previous=this.entries.get(challenge.surface);
    if(previous)return previous.token===token&&previous.serialized===serialized;
    if(this.entries.size>=this.limit||[...this.entries.values()].some(entry=>entry.token===token))return false;
    const entry:Entry={token,serialized,attempts:0,acknowledged:false};
    this.entries.set(challenge.surface,entry);
    this.tick(challenge.surface,entry);
    return this.entries.get(challenge.surface)===entry;
  }
  acknowledge(child:object,raw:unknown):MountPaintChallengeConfirmedV1|null {
    if(this.closed||child!==this.child)return null;
    let ack:MountPaintChallengeAckV1;
    try{ack=parseMountPaintChallengeV1(raw,"browser-actor-mount-paint-challenge-ack")}catch{return null}
    const entry=this.entries.get(ack.surface);
    if(!entry||JSON.stringify({...ack,kind:"browser-actor-mount-paint-challenge"})!==entry.serialized||!this.isCurrent(entry.token,clone(entry)))return null;
    let confirmed:MountPaintChallengeConfirmedV1|null;
    try{confirmed=this.authority.acknowledge(ack)}catch{return null}
    if(!confirmed)return null;
    try{
      const normalized=parseMountPaintChallengeV1(confirmed,"browser-actor-mount-paint-challenge-confirmed");
      if(JSON.stringify({...normalized,kind:"browser-actor-mount-paint-challenge"})!==entry.serialized||!this.isCurrent(entry.token,clone(entry)))return null;
      entry.acknowledged=true;
      return normalized;
    }catch{return null}
  }
  discard(child:object,token:object):void {if(child!==this.child)return;for(const [surface,entry] of this.entries)if(entry.token===token)this.finish(surface,entry,"discarded")}
  retire(child:object,mount:MountTransition):void {if(child!==this.child)return;for(const [surface,entry] of this.entries)if(sameMount(clone(entry).mount,mount))this.finish(surface,entry,"retired")}
  close():void {if(this.closed)return;this.closed=true;for(const [surface,entry] of this.entries)this.finish(surface,entry,"closed")}
  private isCurrent(token:object,challenge:MountPaintChallengeV1):boolean {try{return !this.closed&&this.current(this.child,token,challenge)}catch{return false}}
  private tick(surface:string,entry:Entry):void {
    if(this.entries.get(surface)!==entry)return;
    const challenge=clone(entry);
    if(!this.isCurrent(entry.token,challenge)){this.finish(surface,entry,"retired");return}
    if(entry.attempts>=this.maximum){this.finish(surface,entry,"exhausted");return}
    entry.attempts++;
    try{this.send(challenge)}catch{}
    if(this.entries.get(surface)===entry){
      try{entry.timer=this.timer.set(()=>this.tick(surface,entry),this.intervalMs)}catch{this.finish(surface,entry,"exhausted")}
    }
  }
  private finish(surface:string,entry:Entry,reason:ChallengeRetryEnd["reason"]):void {
    if(this.entries.get(surface)!==entry)return;
    this.entries.delete(surface);
    this.spent.add(entry.token);
    if(entry.timer!==undefined)this.timer.clear(entry.timer);
    this.ended({token:entry.token,challenge:clone(entry),acknowledged:entry.acknowledged,reason});
  }
}
