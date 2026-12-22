/** 🕸️ Selects missing renderer deliveries in their declared order. */
export function selectRendererDeliveriesV1<T extends Readonly<{id:string}>>(deliveries:readonly T[],deferPuzzle:boolean,missing:(delivery:T)=>boolean):T[]{return deliveries.filter(delivery=>(!deferPuzzle||delivery.id!=="puzzle")&&missing(delivery));}

/** 🚦️ Awaits independently admitted deliveries in declared order. */
export async function runRendererDeliveryStagesV1<T extends Readonly<{id:string}>>(deliveries:readonly T[],deferPuzzle:boolean,missing:(delivery:T)=>boolean,signal:AbortSignal,launch:(delivery:T)=>Promise<unknown>):Promise<void>{for(const delivery of selectRendererDeliveriesV1(deliveries,deferPuzzle,missing)){signal.throwIfAborted();await launch(delivery);}signal.throwIfAborted();}

/** 🔏️ Resolves and rechecks one selected delivery after its admission. */
export async function produceRendererDeliveryV1<T extends Readonly<{id:string}>>(deliveries:readonly T[],id:string,deferPuzzle:boolean,missing:(delivery:T)=>boolean,produce:(delivery:T)=>Promise<unknown>):Promise<boolean>{const delivery=deliveries.find(item=>item.id===id);if(!delivery||(deferPuzzle&&id==="puzzle"))throw Error("Invalid renderer engine delivery");if(!missing(delivery))return false;await produce(delivery);return true;}
