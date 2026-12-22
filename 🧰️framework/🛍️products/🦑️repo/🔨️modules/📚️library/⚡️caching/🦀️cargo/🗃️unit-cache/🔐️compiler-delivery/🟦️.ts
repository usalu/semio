type CompilerLaunchV1=Readonly<{inner:readonly string[];args:readonly string[];cwd:string;environment:Readonly<Record<string,string|undefined>>}>;
type CompilerChildV1=Readonly<{pid:number;exited:Promise<number>;kill:()=>void;stdin:unknown}>;
type CompilerDeliveryV1=Readonly<{inner:readonly string[];deliver:(child:CompilerChildV1)=>void|Promise<void>}>;
export type CompilerLaunchOwnerV1=Readonly<{prepare:(launch:CompilerLaunchV1)=>CompilerDeliveryV1}>;

/** 🔐️ Delegates an owned compiler launch and refuses an incomplete delivery. */
export function prepareCompilerDeliveryV1(owner:CompilerLaunchOwnerV1|undefined,inner:readonly string[],args:readonly string[],cwd:string,environment:Readonly<Record<string,string|undefined>>):CompilerDeliveryV1|undefined{
 if(owner===undefined)return undefined;
 const delivery=owner.prepare({inner,args,cwd,environment});
 if(!delivery||!Array.isArray(delivery.inner)||delivery.inner.length===0||delivery.inner.some(value=>typeof value!=="string"||value.length===0)||typeof delivery.deliver!=="function")throw Error("compiler launch owner returned an incomplete delivery");
 return delivery;
}
