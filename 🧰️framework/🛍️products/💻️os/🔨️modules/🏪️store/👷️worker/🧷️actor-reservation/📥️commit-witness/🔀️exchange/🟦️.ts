import {browserActorActionOwnerMatchesV1, parseWitnessExchangeV1, type BrowserActorActionOwnerV1, type WitnessAnswerV1, type WitnessOfferV1} from "@semio-tech/framework/browser-bundle/action-handoff";
type Pending={offer:WitnessOfferV1;resolve:(accepted:boolean)=>void;timer:ReturnType<typeof setTimeout>};
/** 📬️ One bounded request/reply exchange on the held worker actor lifetime. */
export class WorkerWitnessExchangeV1 {
 private next=0;private closed=false;private readonly pending=new Map<number,Pending>();
 private readonly capacity: number;private readonly timeoutMs: number;
 constructor(capacity=8,timeoutMs=30000){this.capacity=capacity;this.timeoutMs=timeoutMs;if(!Number.isSafeInteger(capacity)||capacity<1||capacity>32||!Number.isSafeInteger(timeoutMs)||timeoutMs<1||timeoutMs>300000)throw Error("witness exchange: invalid bounds");}
 offer(clientInstanceId:string,owner:BrowserActorActionOwnerV1,bytes:Uint8Array,send:(offer:WitnessOfferV1)=>void):Promise<boolean>{
  if(this.closed||this.pending.size>=this.capacity||this.next===Number.MAX_SAFE_INTEGER)return Promise.resolve(false);
  const parsed=parseWitnessExchangeV1({kind:"browser-actor-witness-offer",clientInstanceId,owner,offerId:++this.next,bytes:Array.from(bytes)}) as WitnessOfferV1;
  return new Promise(resolve=>{const entry:Pending={offer:parsed,resolve,timer:setTimeout(()=>this.finish(parsed.offerId,false),this.timeoutMs)};this.pending.set(parsed.offerId,entry);try{send(parsed);}catch{this.finish(parsed.offerId,false);}});
 }
 answer(raw:unknown):boolean{let answer:WitnessAnswerV1;try{const parsed=parseWitnessExchangeV1(raw);if(parsed.kind!=="browser-actor-witness-answer")return false;answer=parsed;}catch{return false;}const e=this.pending.get(answer.offerId);if(!e||answer.clientInstanceId!==e.offer.clientInstanceId||!browserActorActionOwnerMatchesV1(e.offer.owner,answer.owner))return false;this.finish(answer.offerId,answer.accepted);return true;}
 cancel(owner:BrowserActorActionOwnerV1):void{for(const [id,e] of this.pending)if(browserActorActionOwnerMatchesV1(e.offer.owner,owner))this.finish(id,false);}
 close():void{this.closed=true;for(const id of this.pending.keys())this.finish(id,false);}
 private finish(id:number,accepted:boolean):void{const e=this.pending.get(id);if(!e)return;this.pending.delete(id);clearTimeout(e.timer);e.resolve(accepted);}
}
