import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 💓️ The declared defaults of a renewed link: silence limit, reconnects, pause and hard deadline. See `./🧬️schema/🔣️.json`. */
export const RENEWAL_DEFAULTS_V1=Object.freeze({...schema.definitions.Defaults.const});

/** 🔗️ The links the contract covers, with how each shows life and what it resumes. */
export const RENEWAL_LINKS_V1=Object.freeze(schema.definitions.Links.const.map(row=>Object.freeze({...row})));

/** 🌐️ A text of the renewal in English and German in one line. */
export function renewalTextV1(key:keyof typeof schema.definitions.Texts.const.en,fields:Readonly<Record<string,string|number>>={}):string{
 const fill=(language:"en"|"de"):string=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]??""));
 return `${fill("en")} / ${fill("de")}`;
}

/** 🔌️ The numbers of one link; every one is finite. */
export type RenewalLinkV1=Readonly<{name:string;silenceMilliseconds?:number;maximumAttempts?:number;backoffInitialMilliseconds?:number;backoffMaximumMilliseconds?:number;deadlineMilliseconds?:number}>;

/** 🚨️ A link that could not be renewed: why (`silent`, `lost`, `exhausted` or `deadline`), how often it was tried and what the last attempt said; `notice` is the bilingual line. */
export class RenewalFailedErrorV1 extends Error{
 readonly link:string;readonly reason:"silent"|"lost"|"exhausted"|"deadline";readonly attempts:number;readonly seconds:number;
 constructor(link:string,reason:"silent"|"lost"|"exhausted"|"deadline",attempts:number,seconds:number,cause?:unknown,detail:string=reason){
  super(renewalTextV1(reason==="deadline"?"deadline":"gaveUp",{link,attempts,seconds,reason:detail}),cause===undefined?undefined:{cause});
  this.name="RenewalFailedErrorV1";this.link=link;this.reason=reason;this.attempts=attempts;this.seconds=seconds;
 }
}

/** 🧰️ What one attempt is given: its number, the resume token the previous attempt left, its own signal (aborted when the link is silent, the deadline passed or the caller cancelled), `heard()` to be called on every sign of life and `keep(token)` to remember what to resume. */
export type RenewalAttemptV1=Readonly<{number:number;resume:unknown;signal:AbortSignal;heard():void;keep(token:unknown):void}>;

const retryableV1=(error:unknown):boolean=>(error as {lost?:boolean}|undefined)?.lost===true||["ECONNRESET","EPIPE","ECONNREFUSED","ECONNABORTED","ETIMEDOUT","UND_ERR_SOCKET"].includes(String((error as {code?:string}|undefined)?.code));

/** 🔁️ Runs `run` on a connection that is renewed instead of waited for: a silence longer than the limit, or a dropped connection (`lost: true` or a socket error code), ends the attempt and starts the next one with the resume token the last one kept, after a growing pause; the whole run, pauses included, ends at the hard deadline, whatever `run` does with its signal. A cancellation of the caller is thrown as its own reason, every other failure of `run` as it is. After the last attempt the failure is a `RenewalFailedErrorV1`. `say` gets the bilingual line of every renewal.
 * @see ./🧪️tests/🟦️.ts */
export async function renewedLinkV1<T>(link:RenewalLinkV1,run:(attempt:RenewalAttemptV1)=>Promise<T>,options:Readonly<{signal?:AbortSignal;say?:(line:string)=>void;sleep?:(milliseconds:number,signal:AbortSignal)=>Promise<void>;now?:()=>number;retryable?:(error:unknown)=>boolean}>={}):Promise<T>{
 const silence=link.silenceMilliseconds??RENEWAL_DEFAULTS_V1.silenceMilliseconds,maximum=link.maximumAttempts??RENEWAL_DEFAULTS_V1.maximumAttempts,initial=link.backoffInitialMilliseconds??RENEWAL_DEFAULTS_V1.backoffInitialMilliseconds,ceiling=link.backoffMaximumMilliseconds??RENEWAL_DEFAULTS_V1.backoffMaximumMilliseconds,limit=link.deadlineMilliseconds??RENEWAL_DEFAULTS_V1.deadlineMilliseconds;
 const now=options.now??Date.now,say=options.say??(()=>undefined),retryable=options.retryable??retryableV1,started=now();
 const sleep=options.sleep??((milliseconds:number,signal:AbortSignal)=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);signal.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});}));
 const whole=new AbortController(),stopWhole=():void=>whole.abort(options.signal?.reason??new Error("aborted")),deadline=setTimeout(()=>whole.abort(new RenewalFailedErrorV1(link.name,"deadline",attempts,Math.max(1,Math.round((now()-started)/1000)))),limit);
 let attempts=0,resume:unknown,lastReason:"silent"|"lost"="lost",last:unknown;
 if(options.signal?.aborted)stopWhole();else options.signal?.addEventListener("abort",stopWhole,{once:true});
 const seconds=():number=>Math.max(1,Math.round((now()-started)/1000));
 try{
  for(;attempts<maximum;){
   whole.signal.throwIfAborted();
   attempts++;
   const own=new AbortController(),number=attempts;let heardAt=now(),silent=false;
   const link2=():void=>own.abort(whole.signal.reason);
   whole.signal.addEventListener("abort",link2,{once:true});
   const watch=setInterval(()=>{if(now()-heardAt>silence){silent=true;own.abort(new Error("silent"));}},Math.max(5,Math.floor(silence/4)));
   const ended=new Promise<never>((_ok,fail)=>{own.signal.addEventListener("abort",()=>fail(own.signal.reason),{once:true});});
   ended.catch(()=>undefined);
   try{
    return await Promise.race([run({number,resume,signal:own.signal,heard:()=>{heardAt=now();},keep:token=>{resume=token;}}),ended]);
   }catch(error){
    last=error;
    if(whole.signal.aborted)throw whole.signal.reason;
    if(silent)lastReason="silent";
    else if(retryable(error))lastReason="lost";
    else throw error;
    if(attempts>=maximum)break;
    say(renewalTextV1(lastReason,{link:link.name,seconds:Math.max(1,Math.round(silence/1000)),cause:String((error as Error|undefined)?.message??error).slice(0,120),attempt:attempts+1,maximum}));
    await sleep(Math.min(ceiling,initial*2**(attempts-1)),whole.signal);
    whole.signal.throwIfAborted();
   }finally{clearInterval(watch);whole.signal.removeEventListener("abort",link2);}
  }
  const failure=new RenewalFailedErrorV1(link.name,"exhausted",attempts,seconds(),last,lastReason);
  say(failure.message);
  throw failure;
 }catch(error){
  if(error instanceof RenewalFailedErrorV1&&error.reason==="deadline")say(error.message);
  throw error;
 }finally{clearTimeout(deadline);options.signal?.removeEventListener("abort",stopWhole);}
}
