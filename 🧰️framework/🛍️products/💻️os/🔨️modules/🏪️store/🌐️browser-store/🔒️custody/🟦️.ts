import schema from "../🧬️schema/🔣️.json" with {type:"json"};

declare const browserCustodyBrand: unique symbol;
export type BrowserCustodyPermitV1 = Readonly<{[browserCustodyBrand]: true}>;

export type BrowserCustodyAcknowledgementV1 = Readonly<{released:number;retained:number}>;
export type BrowserCustodyReleasePortV1 = Readonly<{
 acknowledge(holder:string,options?:Readonly<{signal?:AbortSignal}>):Promise<BrowserCustodyAcknowledgementV1>;
}>;

/** 🧾️ Requires a completed blob-holder release before its recovery journal can be advanced. */
export function requireCompleteBrowserAcknowledgementV1(receipt:unknown): asserts receipt is BrowserCustodyAcknowledgementV1{
 if(typeof receipt!=="object"||receipt===null||Object.keys(receipt).length!==2||!Object.hasOwn(receipt,"released")||!Object.hasOwn(receipt,"retained"))throw new Error("browser-custody.incomplete-acknowledgement");
 const value=receipt as BrowserCustodyAcknowledgementV1;
 if(!Number.isSafeInteger(value.released)||value.released<0||value.retained!==0)throw new Error("browser-custody.incomplete-acknowledgement");
}
const live = new WeakMap<object,string>();

/** 🔐️ Requires the exact document permit while its exclusive browser lock remains held. */
export function requireBrowserCustodyV1(permit:unknown,id:string): asserts permit is BrowserCustodyPermitV1 {
 if(typeof permit!=="object"||permit===null||live.get(permit)!==id)throw Error("browser-custody.original-required");
}

/** 🚱️ The browser did not provide exclusive document authority. */
export class BrowserCustodyUnavailableV1 extends Error{
 readonly reason="unavailable" as const;
 constructor(options?:ErrorOptions){super("browser-custody.unavailable",options);this.name="BrowserCustodyUnavailableV1";}
}

/** 🔐️ Whether a refused lock request means that this browser gives no lock at all. */
export function isBrowserLockUnavailableV1(error:unknown):boolean{
 const reason=(error as {name?:unknown}|null)?.name;
 return typeof reason==="string"&&["SecurityError","NotAllowedError","NotSupportedError","InvalidStateError"].includes(reason);
}

/** 🧤️ Runs one document custody operation while an exact exclusive Web Lock is held. */
export async function withBrowserCustodyV1<T>(locks:Pick<LockManager,"request">|undefined,id:string,run:(permit:BrowserCustodyPermitV1)=>Promise<T>):Promise<T>{
 if(typeof id!=="string"||!id||id.length>schema.definitions.Id.maxLength)throw new TypeError("browser-custody.invalid-document");
 if(typeof locks?.request!=="function")throw new BrowserCustodyUnavailableV1();
 const name=schema.definitions.CustodyProtocol.const.lockPrefix+id;
 let called=false;
 try{
  return await locks.request(name,{ifAvailable:true,mode:"exclusive"},async lock=>{
   called=true;
   if(lock===null||lock.name!==name||lock.mode!=="exclusive")throw Error("browser-custody.busy");
   const permit=Object.freeze({}) as BrowserCustodyPermitV1;
   live.set(permit,id);
   try{return await run(permit);}finally{live.delete(permit);}
  });
 }catch(error){
  if(!called&&isBrowserLockUnavailableV1(error))throw new BrowserCustodyUnavailableV1({cause:error});
  throw error;
 }
}

export function browserCustodyHolderV1(id:string,generation:number):string{
 if(typeof id!=="string"||!id||id.length>schema.definitions.Id.maxLength||!Number.isSafeInteger(generation)||generation<1)throw new TypeError("browser custody: invalid holder");
 return schema.definitions.CustodyProtocol.const.holderPrefix+id.length+":"+id+":"+generation;
}
