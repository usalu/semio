export type SelectionOwnerV1 = { token:number; operationId:string; generation:string; instanceId?:number; windowId?:string; actor?:string; selection?:boolean; cancellable?:boolean; cancelRequested?:boolean; cancel?:()=>void|Promise<unknown> };
export type SelectionWitnessV1 = { actor:string; appInstanceId:number; windowId:string; operationId:string; generation:string; cancelling:boolean };
export function observeSelectionCancellationV1(owner:SelectionOwnerV1, witness:SelectionWitnessV1 | undefined):boolean {
  if (!witness || owner.instanceId === undefined || !owner.windowId || witness.appInstanceId !== owner.instanceId || witness.windowId !== owner.windowId) return false;
  let operation:string, generation:string;
  try { operation=BigInt(owner.operationId).toString(16).padStart(16,"0"); generation=BigInt(owner.generation).toString(16).padStart(16,"0"); } catch { return false; }
  if (witness.operationId !== operation || witness.generation !== generation) return false;
  if (!witness.cancelling) return false;
  return owner.actor !== undefined && owner.actor === witness.actor;
}
export function submissionIsCurrentV1(current:{token:number}|null, token:number):boolean { return current?.token === token; }
