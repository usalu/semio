import {mkdtempSync,realpathSync,rmSync,watch,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {eventSourceStartV1,eventSourceStepV1} from "../../../🤝️shared-worktree/🎣️tiers/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type WatchLivenessPolicyV1=Readonly<{tickMs:number;graceMs:number;liveEveryMs:number;provingEveryMs:number;deadMisses:number}>;
/** 💓️ The declared probe bounds: a dead stream is noticed within about two probe intervals plus two graces. */
export const WATCH_LIVENESS_POLICY_V1:WatchLivenessPolicyV1=Object.freeze(schema.definitions.Policy.const);
/** 🗣️ The notice of a resubscription in every supported language. */
export const formatWatchResubscribedV1=(language:"en"|"de",misses:number):string=>schema.definitions.Texts.const.resubscribed[language].replace("{misses}",String(misses));

export type WatchClockPortsV1=Readonly<{policy?:WatchLivenessPolicyV1;now?:()=>number;schedule?:(tick:()=>void,milliseconds:number)=>()=>void}>;
const every=(tick:()=>void,milliseconds:number):(()=>void)=>{const timer=setInterval(tick,milliseconds);timer.unref?.();return()=>clearInterval(timer);};

/** 💓️ Probes one event stream: `probe` provokes an event and calls `answer` when the stream delivered it; after `deadMisses` unanswered probes in a row `dead` runs once and the proof starts again.
 * @see ./🧬️schema/🔣️.json */
export function createWatchLivenessV1(options:WatchClockPortsV1&Readonly<{probe:(answer:()=>void)=>void;dead:(misses:number)=>void}>):Readonly<{close():void}>{
 const {probe,dead,policy=WATCH_LIVENESS_POLICY_V1,now=Date.now,schedule=every}=options;
 let source=eventSourceStartV1(now()),seen:number|null=null,generation=0;
 const stop=schedule(()=>{
  const step=eventSourceStepV1(source,now(),seen,policy);source=step.next;
  if(source.state==="dead"&&source.misses>=policy.deadMisses){const {misses}=source;generation++;source=eventSourceStartV1(now());seen=null;dead(misses);return;}
  if(!step.probe)return;
  const sent=generation;
  probe(()=>{if(sent===generation)seen=now();});
 },policy.tickMs);
 return Object.freeze({close:stop});
}

export type WatchListenerV1=(event:string,name:string|null)=>void;
export type WatchHandleV1=Readonly<{close():unknown;on(event:"error",listener:(error:unknown)=>void):unknown}>;
/** 🔌️ The watcher port: `fs.watch` in production, a fake that can go silent in tests. */
export type WatchPortV1=(path:string,options:Readonly<{recursive?:boolean;persistent?:boolean}>,listener:WatchListenerV1)=>WatchHandleV1;
export type WatchSubscriberV1=Readonly<{suspend():unknown;resume():unknown}>;
export type LiveWatchV1=Readonly<{close():void;on(event:"error",listener:(error:unknown)=>void):LiveWatchV1}>;
export type WatchCanaryPortsV1=WatchClockPortsV1&Readonly<{watch?:WatchPortV1;directory?:()=>string;touch?:(file:string)=>void;report?:(misses:number)=>void}>;
export type WatchCanaryV1=Readonly<{
 subscribe(subscriber:WatchSubscriberV1):()=>void;
 watch(path:string,options:Readonly<{recursive?:boolean;persistent?:boolean}>,listener:WatchListenerV1,hooks?:Readonly<{resubscribed?:()=>unknown}>):LiveWatchV1;
 settled():Promise<void>;
}>;

/** 🐤️ One canary for all watches of a process: a watched private directory that only this canary writes to. A silent canary means the event service of the machine dropped every stream of the process, so all subscribers close first and then subscribe again, which lets the runtime tear down its shared native stream.
 * @see https://developer.apple.com/documentation/coreservices/file_system_events */
export function createWatchCanaryV1(ports:WatchCanaryPortsV1={}):WatchCanaryV1{
 const open:WatchPortV1=ports.watch??((path,options,listener)=>watch(path,options,(event,name)=>listener(event,name===null?null:String(name))));
 const directoryOf=ports.directory??(()=>mkdtempSync(join(realpathSync(tmpdir()),"semio-watch-canary-")));
 const touch=ports.touch??(file=>writeFileSync(file,String(performance.now())));
 const report=ports.report??(misses=>console.warn(formatWatchResubscribedV1("en",misses)+" / "+formatWatchResubscribedV1("de",misses)));
 const subscribers=new Set<WatchSubscriberV1>();
 let directory:string|undefined,canary:WatchHandleV1|undefined,liveness:Readonly<{close():void}>|undefined,answer:(()=>void)|undefined,renewing=Promise.resolve();
 const listen=():void=>{try{canary=open(directory!,{persistent:false},()=>answer?.());canary.on("error",()=>undefined);}catch{canary=undefined;}};
 const discard=():void=>{if(directory!==undefined)try{rmSync(directory,{recursive:true,force:true});}catch{}};
 const start=():void=>{
  directory=directoryOf();process.once("exit",discard);listen();
  liveness=createWatchLivenessV1({...ports,probe:answered=>{answer=answered;try{touch(join(directory!,"canary"));}catch{}},dead:misses=>{renewing=renewing.then(()=>renew(misses));}});
 };
 const renew=async(misses:number):Promise<void>=>{
  const held=[...subscribers];
  await Promise.allSettled(held.map(async subscriber=>subscriber.suspend()));
  canary?.close();
  if(directory===undefined)return;
  listen();
  await Promise.allSettled(held.filter(subscriber=>subscribers.has(subscriber)).map(async subscriber=>subscriber.resume()));
  report(misses);
 };
 const stop=():void=>{liveness?.close();canary?.close();process.off("exit",discard);discard();liveness=canary=directory=answer=undefined;};
 const subscribe=(subscriber:WatchSubscriberV1):(()=>void)=>{
  subscribers.add(subscriber);
  if(directory===undefined)start();
  return()=>{if(subscribers.delete(subscriber)&&subscribers.size===0)stop();};
 };
 return Object.freeze({
  subscribe,
  settled:()=>renewing,
  watch(path,options,listener,hooks={}){
   const errors:((error:unknown)=>void)[]=[],fail=(error:unknown):void=>{if(errors.length===0)throw error;for(const receive of errors)receive(error);};
   let handle:WatchHandleV1|undefined,closed=false;
   const attach=():void=>{handle=open(path,options,listener);handle.on("error",fail);};
   attach();
   const unsubscribe=subscribe({suspend:()=>{handle?.close();handle=undefined;},resume:async()=>{if(closed)return;try{attach();await hooks.resubscribed?.();}catch(error){fail(error);}}});
   const live:LiveWatchV1=Object.freeze({close:()=>{if(closed)return;closed=true;unsubscribe();handle?.close();},on:(_event:"error",receive:(error:unknown)=>void)=>{errors.push(receive);return live;}});
   return live;
  },
 });
}

/** 🐤️ The canary of this process; every long-running watch subscribes here. */
export const processWatchCanaryV1:WatchCanaryV1=createWatchCanaryV1();
