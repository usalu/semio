/** 🧹 An authoritative observer must cover every process owned by one action, including reparented descendants. */
export type OwnedProcessScope = Readonly<{id:string}>;
export type OwnedObservation = Readonly<{kind:"complete"; alive:readonly string[]}> | Readonly<{kind:"unavailable"}>;
export type OwnedReapPort = Readonly<{
  observe(scope:OwnedProcessScope):Promise<OwnedObservation>;
  reap(scope:OwnedProcessScope):Promise<void>;
  now():number;
  wait(milliseconds:number):Promise<void>;
}>;
/** 🧾 Completion is returned only after complete observation proves the owned tree empty. */
export async function awaitOwnedTreeReap(scope:OwnedProcessScope,port:OwnedReapPort,deadline:number,interval:number):Promise<void>{
  if(!scope.id||!Number.isFinite(deadline)||!Number.isFinite(interval)||!(interval>0))throw Error("invalid owned reap contract");
  let signalled=false;
  for(;;){
    const observation=await port.observe(scope);
    if(observation.kind!=="complete")throw Error("owned process observation unavailable");
    if(observation.alive.length===0)return;
    if(port.now()>=deadline)throw Error("owned process reap deadline");
    if(!signalled){await port.reap(scope);signalled=true;}
    await port.wait(interval);
  }
}
/** 🪪 A started result requires the original root close; no-start proves no child was created. */
export type OwnedRun<T> = Readonly<{kind:"not-started";result:T}> | Readonly<{kind:"started";scope:OwnedProcessScope;result:T}>;
/** 🛡️ Keeps the caller from receiving a started result until the original process owner is reaped. */
export async function completeOwnedRun<T>(run:OwnedRun<T>,port:OwnedReapPort,deadline:number,interval:number):Promise<T>{
  if(run.kind==="started")await awaitOwnedTreeReap(run.scope,port,deadline,interval);
  return run.result;
}
