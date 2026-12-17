/** 🧷 Holds a machine-gate callback until a caller proves its process tree was reaped. */
export type Grant = Readonly<{environment:Readonly<Record<string,string>>; inherited:boolean; bypassed:boolean; reservedMegabytes:number}>;
export type Gate = (body:(grant:Grant)=>Promise<void>)=>Promise<void>;
export type RemoteGrant = Readonly<{environment:Readonly<Record<string,string>>; releaseAfter(reaped:Promise<void>):Promise<void>}>;
export async function openRemoteGrant(gate:Gate, signal:AbortSignal, minimumMegabytes:number):Promise<RemoteGrant> {
  let publish!:(grant:RemoteGrant)=>void, fail!:(error:unknown)=>void, release!:()=>void;
  const ready=new Promise<RemoteGrant>((resolve,reject)=>{publish=resolve;fail=reject;});
  const held=new Promise<void>(resolve=>{release=resolve;});
  let done:Promise<void>, entered=false;
  done=Promise.resolve().then(()=>gate(async grant=>{
    entered=true;
    signal.throwIfAborted();
    if(grant.inherited||grant.bypassed||grant.reservedMegabytes<minimumMegabytes)throw Error("remote capacity requires a distinct full machine grant");
    let released=false;
    const lease:RemoteGrant=Object.freeze({
      environment:Object.freeze({...grant.environment}),
      async releaseAfter(reaped) {
        if(released)return done;
        await reaped;
        if(!released){released=true;release();}
        return done;
      },
    });
    publish(lease);
    await held;
  })).then(()=>{if(!entered)throw Error("machine gate returned without admission");}).catch(error=>{fail(error);throw error;});
  void done.catch(()=>undefined);
  return ready;
}
