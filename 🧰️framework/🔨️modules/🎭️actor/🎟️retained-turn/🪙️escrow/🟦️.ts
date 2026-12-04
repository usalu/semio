/** 🪙️ Validates cumulative SRE1 escrow against independently issued origin scopes. */
export type EscrowAmount = Readonly<{items:number;copy:number;work:number;release:number;capacity:number}>;
export type EscrowRow = Readonly<{source:readonly string[];destination:string;extent:string;serial:string;originEpoch:string;status:number;held:EscrowAmount;redeemed:EscrowAmount;released:EscrowAmount}>;
export type EscrowSnapshot = Readonly<{source:readonly string[];revision:string;acknowledged:string;rows:readonly EscrowRow[]}>;
function escrowDebitJournalFactory(){
const axes=["items","copy","work","release","capacity"] as const;
const zero=():Record<typeof axes[number],number>=>({items:0,copy:0,work:0,release:0,capacity:0});
const fail=():never=>{throw Error("original-escrow.receipt-refused")};
const integer=(n:number)=>{if(!Number.isSafeInteger(n)||n<0)fail();return n};
const identity=(s:string,nonzero=true)=>{if(typeof s!=="string"||!(/^(0|[1-9][0-9]*)$/).test(s))fail();const n=BigInt(s);if(n>0xffffffffffffffffn||(nonzero&&n===0n))fail();return s};
const amounts=(v:EscrowAmount)=>{if(!v||typeof v!=="object")fail();const a=zero();for(const k of axes)a[k]=integer(v[k]);return a};
const add=(a:number,b:number)=>integer(a+b);
const tuple=(v:readonly string[])=>{if(!Array.isArray(v)||v.length!==3)fail();return v.map(x=>identity(x)).join(":")};
function applyEscrowDebit(remaining:EscrowAmount,ceiling:EscrowAmount,debit:EscrowAmount):EscrowAmount{const current=amounts(remaining),maximum=amounts(ceiling),next=zero();if(!debit||typeof debit!=="object")fail();for(const k of axes){if(!Number.isSafeInteger(debit[k])||current[k]>maximum[k])fail();const value=current[k]-debit[k];if(!Number.isSafeInteger(value)||value<0||value>maximum[k])fail();next[k]=value}return next}
function planEscrowDebit(physical:EscrowAmount,redeemed:EscrowAmount,priorHeld:EscrowAmount,held:EscrowAmount,remaining:EscrowAmount,ceiling:EscrowAmount):{fresh:EscrowAmount;held:EscrowAmount;debit:EscrowAmount;remaining:EscrowAmount}{const actual=amounts(physical),paid=amounts(redeemed),prior=amounts(priorHeld),current=amounts(held),fresh=zero(),debit=zero();for(const k of axes){if(paid[k]>actual[k])fail();fresh[k]=actual[k]-paid[k];debit[k]=add(fresh[k],add(current[k],paid[k]))-prior[k];if(!Number.isSafeInteger(debit[k]))fail()}return{fresh,held:current,debit,remaining:applyEscrowDebit(remaining,ceiling,debit)}}

function decodeEscrowSnapshot(bytes:Uint8Array):EscrowSnapshot{
 if(!(bytes instanceof Uint8Array)||bytes.length<48||bytes[0]!==83||bytes[1]!==82||bytes[2]!==69||bytes[3]!==49)fail();const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength),count=view.getUint32(4,true);if(count>32||bytes.length!==48+count*184)fail();
 const word=(offset:number)=>view.getBigUint64(offset,true),safe=(v:bigint)=>{if(v>BigInt(Number.MAX_SAFE_INTEGER))fail();return Number(v)},source=[word(8).toString(),word(16).toString(),word(24).toString()],revision=word(32).toString(),acknowledged=word(40).toString(),rows:EscrowRow[]=[];
 for(let i=0;i<count;i++){const start=48+i*184,w=(n:number)=>word(start+n*8),value=(n:number):EscrowAmount=>({items:safe(w(n)),copy:safe(w(n+1)),work:safe(w(n+2)),release:safe(w(n+3)),capacity:safe(w(n+4))});rows.push({source:[w(0).toString(),w(1).toString(),w(2).toString()],destination:w(3).toString(),extent:w(4).toString(),serial:w(5).toString(),originEpoch:w(6).toString(),status:safe(w(7)),held:value(8),redeemed:value(13),released:value(18)})}
 return{source,revision,acknowledged,rows};
}

class EscrowDebitJournal {
 #source:string|undefined;#revision=0n;#serial=0n;#lastIssued=0n;#lastReceived=0n;#rows=new Map<string,EscrowRow>();#origins=new Map<string,{grant:EscrowAmount;fresh:EscrowAmount}>();#redeemed=new Map<string,EscrowAmount>();#funding=new Map<string,string>();#received=new Set<string>();
 get retainedOriginCount():number{return this.#origins.size}
 issue(epoch:string,grant:EscrowAmount):void{identity(epoch);const n=BigInt(epoch);let pending=0;for(const id of this.#origins.keys())if(!this.#received.has(id))pending++;if(n<=this.#lastIssued||this.#origins.size>=66||pending>=2)fail();const authorized=amounts(grant);this.#origins.set(epoch,{grant:authorized,fresh:zero()});this.#lastIssued=n}
 discard(epoch:string):void{identity(epoch);if(!this.#origins.has(epoch)||this.#received.has(epoch)||this.#redeemed.has(epoch))fail();for(const [key,row] of this.#rows)if(row.originEpoch===epoch||this.#funding.get(key)===epoch)fail();this.#origins.delete(epoch)}
 succeedFunded(epoch:string,remaining:EscrowAmount,ceiling:EscrowAmount):{held:EscrowAmount;remaining:EscrowAmount}{identity(epoch);const origin=this.#origins.get(epoch)??fail();if(this.#received.has(epoch))fail();const held=zero();for(const row of this.#rows.values())for(const k of axes)held[k]=add(held[k],row.held[k]-row.redeemed[k]-row.released[k]);for(const k of axes)if(add(add(origin.fresh[k],this.#redeemed.get(epoch)?.[k]??0),held[k])>origin.grant[k])fail();const next=applyEscrowDebit(remaining,ceiling,held),funding=new Map(this.#funding);for(const [key,row] of this.#rows)if(row.status!==2)funding.set(key,epoch);this.#funding=funding;return{held,remaining:next}}
 receiveFunded(epoch:string,physical:EscrowAmount,snapshot:EscrowSnapshot,remaining:EscrowAmount,ceiling:EscrowAmount):{fresh:EscrowAmount;held:EscrowAmount;debit:EscrowAmount;remaining:EscrowAmount}{
  identity(epoch);const issued=this.#origins.get(epoch)??fail();if(BigInt(epoch)<=this.#lastReceived||this.#received.has(epoch)||!snapshot||typeof snapshot!=="object")fail();const spent=amounts(physical),source=tuple(snapshot.source);if(this.#source!==undefined&&this.#source!==source)fail();
  identity(snapshot.revision);identity(snapshot.acknowledged,false);const revision=BigInt(snapshot.revision),acknowledged=BigInt(snapshot.acknowledged);if(revision!==this.#revision+1n||acknowledged!==this.#revision||!Array.isArray(snapshot.rows)||snapshot.rows.length>32)fail();
  const rows=new Map<string,EscrowRow>(),deltas=zero(),funding=new Map(this.#funding),redeemedByOrigin=new Map(this.#redeemed);let previous=0n,high=this.#serial;
  for(const raw of snapshot.rows){if(!raw||typeof raw!=="object")fail();const key=identity(raw.serial),serial=BigInt(key);if(serial<=previous||tuple(raw.source)!==source)fail();previous=serial;identity(raw.destination);identity(raw.extent,false);identity(raw.originEpoch);if(!this.#origins.has(raw.originEpoch)||!([1,2].includes(raw.status)))fail();
   const held=amounts(raw.held),redeemed=amounts(raw.redeemed),released=amounts(raw.released),old=this.#rows.get(key);if(!old&&(serial<=this.#serial||raw.originEpoch!==epoch))fail();if(serial>high)high=serial;const funded=(old?funding.get(key):raw.originEpoch)??fail();funding.set(key,funded);const total=amounts(redeemedByOrigin.get(funded)??zero());
   if(old&&(old.destination!==raw.destination||old.extent!==raw.extent||old.originEpoch!==raw.originEpoch||old.status===2&&raw.status!==2))fail();
   for(const k of axes){if(add(redeemed[k],released[k])>held[k]||(raw.status===2&&redeemed[k]+released[k]!==held[k]))fail();if(old&&(held[k]<old.held[k]||redeemed[k]<old.redeemed[k]||released[k]<old.released[k]||old.status===2&&(held[k]!==old.held[k]||redeemed[k]!==old.redeemed[k]||released[k]!==old.released[k])))fail();const delta=redeemed[k]-(old?.redeemed[k]??0);deltas[k]=add(deltas[k],delta);total[k]=add(total[k],delta)}redeemedByOrigin.set(funded,total);
   rows.set(key,{...raw,source:[...raw.source],held,redeemed,released});
  }
  for(const [key,old] of this.#rows)if(!rows.has(key)){if(old.status!==2)fail();funding.delete(key)}
  const totalHeld=zero(),priorHeld=zero();for(const row of this.#rows.values())for(const k of axes)priorHeld[k]=add(priorHeld[k],row.held[k]-row.redeemed[k]-row.released[k]);
  const totals=new Map<string,ReturnType<typeof zero>>();for(const [key,row] of rows){const id=funding.get(key)??fail();let t=totals.get(id);if(!t){t=zero();totals.set(id,t)}for(const k of axes){const held=row.held[k]-row.redeemed[k]-row.released[k];t[k]=add(t[k],held);totalHeld[k]=add(totalHeld[k],held)}}
  const plan=planEscrowDebit(spent,deltas,priorHeld,totalHeld,remaining,ceiling),fresh=plan.fresh;
  for(const [id,origin] of this.#origins)for(const k of axes){const used=add(add(origin.fresh[k],id===epoch?fresh[k]:0),add(totals.get(id)?.[k]??0,redeemedByOrigin.get(id)?.[k]??0));if(used>origin.grant[k])fail()}
  this.#origins.set(epoch,{grant:issued.grant,fresh:amounts(fresh)});this.#source=source;this.#revision=revision;this.#serial=high;this.#rows=rows;this.#funding=funding;this.#redeemed=redeemedByOrigin;this.#received.add(epoch);this.#lastReceived=BigInt(epoch);const retained=new Set<string>();for(const [key,row] of rows){retained.add(row.originEpoch);retained.add(funding.get(key)??fail())}for(const id of this.#received)if(!retained.has(id)){this.#origins.delete(id);this.#redeemed.delete(id);this.#received.delete(id)}return plan;
 }
}
return{EscrowDebitJournal,decodeEscrowSnapshot,applyEscrowDebit,planEscrowDebit};
}
/** 📚️ Exposes the SRE1 decoder and journal. The pure planner checks arithmetic, not reservation authenticity. */
export const {EscrowDebitJournal,decodeEscrowSnapshot,applyEscrowDebit,planEscrowDebit}=escrowDebitJournalFactory();

/** 🧵️ Embeds the same validator in the browser's generated worker source. */
export function escrowDebitJournalSource():string{return `const {EscrowDebitJournal,decodeEscrowSnapshot,applyEscrowDebit,planEscrowDebit}=(${escrowDebitJournalFactory.toString()})()`}
