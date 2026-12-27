import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const,texts=schema.definitions.Texts.const;

/** 🚦️ The numbers of the admission, as authored in `./🧬️schema/🔣️.json`. */
export type RemoteCacheAdmissionPolicyV1=Readonly<typeof policy>;
export const REMOTE_CACHE_ADMISSION_POLICY_V1:RemoteCacheAdmissionPolicyV1=Object.freeze({...policy});

/** 📨️ What the admission needs to know of a request: the peer (client address), whether its body is bulk (declared length at least `bulkBytes`, or unknown), whether it is the status request, which has one slot above the ceiling, whether it writes, and its class (`background` traffic that can wait; every other request is `foreground`). */
export type RemoteCacheAdmissionRequestV1=Readonly<{peer?:string|undefined;bulk:boolean;write?:boolean;status?:boolean;priority?:"foreground"|"background"}>;

/** 🚫️ Why a request was refused: `ceiling` (all slots run), `peer` (this peer holds its share), `bulk` (uploads hold their share), `write` (writes hold their share, the rest is kept for reads), `background` (background traffic holds its share while foreground traffic runs or waits), `queue` (the queue is full). */
export type RemoteCacheAdmissionReasonV1="ceiling"|"peer"|"bulk"|"write"|"background"|"queue";

/** 🎟️ The answer: a slot to `release` once (after `waitedMilliseconds` in the queue), or a refusal with the seconds to wait and its sentence in both languages. */
export type RemoteCacheAdmissionV1=Readonly<{admitted:true;waitedMilliseconds:number;release():void}>|Readonly<{admitted:false;reason:RemoteCacheAdmissionReasonV1;retryAfterSeconds:number;text:Readonly<{en:string;de:string}>}>;

/** 📊️ What the admission holds now. */
export type RemoteCacheAdmissionStateV1=Readonly<{active:number;queued:number;bulk:number;writes:number;background:number;peers:number;largestPeer:number}>;

/** 🔢️ The derived limits of one ceiling: slots per peer, the number of running requests from which the peer share is enforced, slots for bulk, slots for background while foreground is present places in the queue, slots for writes and places of the queue writes may take.
 * @see ./🧪️tests/🐍️.py */
export function remoteCacheAdmissionLimitsV1(ceiling:number,rules:RemoteCacheAdmissionPolicyV1=policy):Readonly<{peer:number;peerContention:number;bulk:number;background:number;queue:number;write:number;writeQueue:number}>{
 const queue=Math.max(1,Math.ceil(ceiling*rules.queuePercentOfCeiling/100));
 return Object.freeze({peer:Math.min(ceiling,Math.max(rules.peerFloor,Math.ceil(ceiling*rules.peerPercentOfCeiling/100))),peerContention:Math.ceil(ceiling*rules.peerContentionPercentOfCeiling/100),bulk:Math.max(1,Math.floor(ceiling*rules.bulkPercentOfCeiling/100)),background:Math.max(1,Math.floor(ceiling*rules.backgroundPercentOfCeiling/100)),queue,write:Math.max(1,Math.floor(ceiling*rules.writePercentOfCeiling/100)),writeQueue:Math.max(1,Math.floor(queue*rules.writePercentOfCeiling/100))});
}

/** 🗣️ One sentence of the admission texts in both languages. */
export function remoteCacheAdmissionTextV1(reason:RemoteCacheAdmissionReasonV1,fields:Readonly<Record<string,string|number>>):Readonly<{en:string;de:string}>{
 const fill=(language:"en"|"de"):string=>texts[language][reason].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]??""));
 return Object.freeze({en:fill("en"),de:fill("de")});
}

/** 🚦️ Creates the admission of one server: at most `ceiling` requests run, a peer holds at most its share, bulk bodies at most theirs, writes at most theirs (so reads always keep the rest of the slots and of the queue), background requests at most theirs while a foreground request runs or waits (a waiting foreground request is served before an older background one), what does not fit waits first-in first-out for at most `waitMilliseconds` and then is refused with a jittered retry-after. `timer` starts a timeout and returns its cancel, `random` gives [0,1) and `now` the clock; all three are the real ones unless a test hands in its own.
 * @see ./🧪️tests/🐍️.py */
export function createRemoteCacheAdmissionV1(input:Readonly<{ceiling:number;policy?:RemoteCacheAdmissionPolicyV1;now?:()=>number;random?:()=>number;timer?:(milliseconds:number,run:()=>void)=>()=>void}>):Readonly<{enter(request:RemoteCacheAdmissionRequestV1):Promise<RemoteCacheAdmissionV1>;state():RemoteCacheAdmissionStateV1;limits:ReturnType<typeof remoteCacheAdmissionLimitsV1>}>{
 const rules=input.policy??policy,ceiling=Math.max(1,Math.floor(input.ceiling)),limits=remoteCacheAdmissionLimitsV1(ceiling,rules),clock=input.now??Date.now,random=input.random??Math.random;
 const timer=input.timer??((milliseconds:number,run:()=>void)=>{const handle=setTimeout(run,milliseconds);handle.unref?.();return ()=>{clearTimeout(handle);};});
 type Waiting={request:RemoteCacheAdmissionRequestV1;at:number;settle:(answer:RemoteCacheAdmissionV1)=>void;cancel:()=>void};
 const peers=new Map<string,number>(),queue:Waiting[]=[];let active=0,bulk=0,writes=0,background=0,statusHeld=false;
 const isBackground=(request:RemoteCacheAdmissionRequestV1):boolean=>request.priority==="background";
 const foregroundPresent=():boolean=>active>background||queue.some(waiting=>!isBackground(waiting.request));
 const peerOf=(request:RemoteCacheAdmissionRequestV1):string=>request.peer??"";
 const reasonOf=(request:RemoteCacheAdmissionRequestV1):RemoteCacheAdmissionReasonV1|undefined=>active>=ceiling?"ceiling":(peers.get(peerOf(request))??0)>=limits.peer&&active>=limits.peerContention?"peer":request.bulk&&bulk>=limits.bulk?"bulk":request.write===true&&writes>=limits.write?"write":isBackground(request)&&background>=limits.background&&foregroundPresent()?"background":undefined;
 const grant=(request:RemoteCacheAdmissionRequestV1,at:number,above:boolean):RemoteCacheAdmissionV1=>{
  const peer=peerOf(request);active++;peers.set(peer,(peers.get(peer)??0)+1);if(request.bulk)bulk++;if(request.write===true)writes++;if(isBackground(request))background++;if(above)statusHeld=true;
  let released=false;
  return Object.freeze({admitted:true,waitedMilliseconds:Math.max(0,clock()-at),release:()=>{
   if(released)return;released=true;active--;const left=(peers.get(peer)??1)-1;if(left<=0)peers.delete(peer);else peers.set(peer,left);if(request.bulk)bulk--;if(request.write===true)writes--;if(isBackground(request))background--;if(above)statusHeld=false;pump();
  }});
 };
 const refuse=(reason:RemoteCacheAdmissionReasonV1,fill:number):RemoteCacheAdmissionV1=>{
  const span=Math.ceil((rules.retryAfterMaxSeconds-rules.retryAfterMinSeconds)*Math.min(1,Math.max(0,fill))),seconds=rules.retryAfterMinSeconds+Math.floor(random()*(span+1));
  return Object.freeze({admitted:false,reason,retryAfterSeconds:seconds,text:remoteCacheAdmissionTextV1(reason,{ceiling,queued:queue.length,peer:limits.peer,bulk:limits.bulk,write:limits.write,background:limits.background,seconds})});
 };
 const pump=():void=>{
  for(let again=true;again;){
   again=false;
   const found=queue.findIndex(waiting=>!isBackground(waiting.request)&&reasonOf(waiting.request)===undefined),at=found>=0?found:queue.findIndex(waiting=>reasonOf(waiting.request)===undefined);
   if(at<0)return;
   const waiting=queue.splice(at,1)[0]!;waiting.cancel();waiting.settle(grant(waiting.request,waiting.at,false));again=true;
  }
 };
 return Object.freeze({
  limits,
  state:()=>({active,queued:queue.length,bulk,writes,background,peers:peers.size,largestPeer:Math.max(0,...peers.values())}),
  enter:(request:RemoteCacheAdmissionRequestV1):Promise<RemoteCacheAdmissionV1>=>{
   const at=clock(),reason=reasonOf(request);
   if(reason===undefined)return Promise.resolve(grant(request,at,false));
   if(request.status===true&&!statusHeld&&reason==="ceiling")return Promise.resolve(grant(request,at,true));
   if(request.status===true||queue.length>=limits.queue||request.write===true&&queue.filter(waiting=>waiting.request.write===true).length>=limits.writeQueue)return Promise.resolve(refuse(request.status===true?reason:"queue",1));
   return new Promise<RemoteCacheAdmissionV1>(settle=>{
    const waiting:Waiting={request,at,settle,cancel:()=>{}};
    waiting.cancel=timer(rules.waitMilliseconds,()=>{const found=queue.indexOf(waiting);if(found<0)return;queue.splice(found,1);settle(refuse(reasonOf(request)??"ceiling",(queue.length+1)/limits.queue));});
    queue.push(waiting);
   });
  },
 });
}
