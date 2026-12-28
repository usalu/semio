/** ⏱️ The two clocks of a tool promotion: building and waiting for memory or a capacity grant have their own limits. A process tree waits exactly between the `open` and the `close` `admission-wait` record its processes write on standard error (the capacity gate, the upgrade of a grant and every other declared admission queue); everything else, silence included, is building. Pure but for the injected clock and timer.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py
 * @see ../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts `beginAdmissionWaitV1` */
import {admissionWaitEdgeOfLineV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import type {CheckoutServesWaitingV1} from "../../🍽️serves/🟦️.ts";

export type PromotionLimitsV1=Readonly<{buildMilliseconds:number;waitMilliseconds:number}>;
/** 🧮️ The time counted up to `atMs`; `line` is the last line of the gate or guard said while waiting. */
export type PromotionClockV1=Readonly<{atMs:number;waiting:boolean;buildMilliseconds:number;waitMilliseconds:number;line:string}>;
export type PromotionExpiryV1="build"|"wait";
/** 🔌️ The injected clock (`now`), timer (`after`, answering its cancellation), the end of a promotion at a limit and the news of its wait, `undefined` once it builds again. */
export type PromotionWatchPortsV1=Readonly<{limits:PromotionLimitsV1;memoryLine:RegExp;now():number;after(milliseconds:number,run:()=>void):()=>void;expire(by:PromotionExpiryV1):void;waiting?(value:CheckoutServesWaitingV1|undefined):void}>;
export type PromotionWatchV1=Readonly<{feed(text:string):void;clock():PromotionClockV1;close():void}>;

const partialCharacters=4096;

/** ⏳️ The clock moved to `atMs`: the time since it last moved counts as waiting or as building. Pure. */
export function promotionClockAtV1(clock:PromotionClockV1,atMs:number):PromotionClockV1{
 const passed=Math.max(0,atMs-clock.atMs);
 return{...clock,atMs:clock.atMs+passed,buildMilliseconds:clock.buildMilliseconds+(clock.waiting?0:passed),waitMilliseconds:clock.waitMilliseconds+(clock.waiting?passed:0)};
}

/** 📨️ The clock after one line said at `atMs`: a record opens or closes the wait at once; while waiting, a line of the gate or guard is kept. Pure. */
export function promotionClockLineV1(clock:PromotionClockV1,atMs:number,line:string,memoryLine:RegExp):PromotionClockV1{
 const moved=promotionClockAtV1(clock,atMs),edge=admissionWaitEdgeOfLineV1(line);
 if(edge!==undefined)return{...moved,waiting:edge==="open"};
 return moved.waiting&&memoryLine.test(line)?{...moved,line}:moved;
}

/** 🪓️ Which limit the clock reached. Pure. */
export const promotionClockExpiredV1=(clock:PromotionClockV1,limits:PromotionLimitsV1):PromotionExpiryV1|null=>clock.buildMilliseconds>=limits.buildMilliseconds?"build":clock.waitMilliseconds>=limits.waitMilliseconds?"wait":null;

/** 👁️ Watches one promotion: `feed` takes its standard error as it arrives, the timer ends it at the limit of what it does now, and `close` stops the watch. */
export function createPromotionWatchV1(ports:PromotionWatchPortsV1):PromotionWatchV1{
 let clock:PromotionClockV1={atMs:ports.now(),waiting:false,buildMilliseconds:0,waitMilliseconds:0,line:""},partial="",closed=false,cancel=():void=>{},told="";
 const close=():void=>{closed=true;cancel();};
 const arm=():void=>{
  cancel();
  cancel=ports.after(Math.max(0,clock.waiting?ports.limits.waitMilliseconds-clock.waitMilliseconds:ports.limits.buildMilliseconds-clock.buildMilliseconds),()=>{
   if(closed)return;
   clock=promotionClockAtV1(clock,ports.now());
   const by=promotionClockExpiredV1(clock,ports.limits);
   if(by===null){arm();return;}
   close();ports.expire(by);
  });
 };
 const tell=():void=>{
  const next=clock.waiting?clock.line+"\n":"";
  if(next===told)return;told=next;
  ports.waiting?.(clock.waiting?{atMs:clock.atMs,waitedMs:clock.waitMilliseconds,line:clock.line}:undefined);
 };
 arm();
 return Object.freeze({
  feed(text:string):void{
   if(closed)return;
   const lines=(partial+text).split("\n");partial=(lines.pop()??"").slice(-partialCharacters);
   if(lines.length===0)return;
   const waiting=clock.waiting,at=ports.now();
   for(const line of lines){clock=promotionClockLineV1(clock,at,line.replace(/\r$/u,""),ports.memoryLine);tell();}
   if(clock.waiting!==waiting)arm();
  },
  clock:()=>closed?clock:promotionClockAtV1(clock,ports.now()),
  close(){if(closed)return;clock=promotionClockAtV1(clock,ports.now());close();},
 });
}
