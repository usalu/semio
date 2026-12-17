/** 🛡️ Reject a worker backend without pre-execution containment and an authoritative empty proof. */
export function admitBackendV1(backend){
 return typeof backend?.id==="string"&&backend.id!==""&&backend.establishedBeforeExecution===true&&backend.preventsEscape===true&&backend.provesEmpty===true;
}
/** 🎟️ Model exclusive reservation custody; this is a ticket-local contract, not an OS backend. */
export function createCustodyV1({identity,release}){
 if(typeof identity?.id!=="string"||identity.id===""||typeof identity?.generation!=="string"||identity.generation===""||typeof release!=="function")throw new TypeError("invalid custody");
 const key=Object.freeze({...identity});let status="owned",busy=false;
 const same=receipt=>receipt?.empty===true&&receipt.identity?.id===key.id&&receipt.identity?.generation===key.generation;
 const reconcile=async(required,{observe,timeoutMs})=>{
  if(status!==required||busy)throw new Error("custody unavailable");
  if(typeof observe!=="function"||!Number.isFinite(timeoutMs)||timeoutMs<0)throw new TypeError("invalid reconciliation");
  busy=true;let timer;
  try{
   const result=await Promise.race([Promise.resolve().then(observe).catch(()=>undefined),new Promise(resolve=>{timer=setTimeout(()=>resolve(undefined),timeoutMs);})]);
   if(!same(result))return false;
   release();status="released";return true;
  }finally{clearTimeout(timer);busy=false;}
 };
 return Object.freeze({
  state:()=>status,
  reconcile:options=>reconcile("owned",options),
  async transfer(accept,timeoutMs=5000){
   if(status!=="owned"||busy)throw new Error("custody unavailable");
   if(typeof accept!=="function"||!Number.isFinite(timeoutMs)||timeoutMs<0)throw new TypeError("invalid transfer");
   busy=true;let timer;
   try{
    let active=false;
    const claim=Object.freeze({identity:key,reconcile:options=>{if(!active)throw new Error("custody unavailable");return reconcile("transferred",options);}});
    const accepted=await Promise.race([Promise.resolve().then(()=>accept(claim)).catch(()=>false),new Promise(resolve=>{timer=setTimeout(()=>resolve(false),timeoutMs);})]);
    if(accepted!==true)return false;
    status="transferred";active=true;return true;
   }finally{clearTimeout(timer);busy=false;}
  }
 });
}
