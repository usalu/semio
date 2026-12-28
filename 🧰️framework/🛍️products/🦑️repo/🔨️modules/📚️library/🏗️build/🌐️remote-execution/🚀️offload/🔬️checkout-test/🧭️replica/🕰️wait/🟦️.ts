import rules from "./🔣️.json" with {type:"json"};

/** 🕰️ What a worker waits for while its replica catches up with the cut of a request. */
export type CheckoutWaitFactsV1=Readonly<{waitedMilliseconds:number;leftMilliseconds:number;detail:string}>;

/** 🧾️ Bounded progress fields shared by the worker's text and structured state notes. */
export const checkoutWaitFieldsV1=(facts:CheckoutWaitFactsV1)=>({
 seconds:Math.floor(Math.max(0,facts.waitedMilliseconds)/1000),
 left:Math.ceil(Math.max(0,facts.leftMilliseconds)/1000),
 detail:facts.detail.replace(/[\r\n]+/gu," ").slice(0,240),
});

/** 🗣️ The line a worker writes while it waits for its replica (`[replica] waiting 3s for ...: g1-server 1489:1118600 > 1489:1106422 (5s left)`): how long it waited, who is missing what (the cursors the requester holds and the replica lacks, named by `checkoutTestBehindDetailV1`) and how long it will still wait; the state view of the client reads it with `rule` (state `waiting-on-worker`, step `checkout`, groups `seconds`, `detail`, `left`). One line, no newline, detail cut to 240 characters. Pure.
 * @see ./🔣️.json */
export function checkoutWaitLineV1(facts:CheckoutWaitFactsV1):string{
 const values:Record<string,string|number>=checkoutWaitFieldsV1(facts);
 return rules.prefix+rules.line.replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]??"?"));
}

/** ⏱️ A reporter that writes the first line at once and then one line per `everyMilliseconds` or whenever the detail changed, so a wait of eight seconds says what it waits for from the first second without a line per poll. */
export function checkoutWaitReporterV1(write:(line:string)=>void,now:()=>number=Date.now):(facts:CheckoutWaitFactsV1)=>void{
 return observeCheckoutWaitV1(facts=>write(checkoutWaitLineV1(facts)),now);
}

/** 🩺️ Reports the first observation, changed gaps, and paced updates while the gap remains. */
export function observeCheckoutWaitV1(emit:(facts:CheckoutWaitFactsV1)=>void,now:()=>number):(facts:CheckoutWaitFactsV1)=>void{
 let lastAt=-Infinity,lastDetail:string|undefined;
 return facts=>{
  const at=now();
  if(facts.detail===lastDetail&&at-lastAt<rules.everyMilliseconds)return;
  lastAt=at;lastDetail=facts.detail;emit(facts);
 };
}
