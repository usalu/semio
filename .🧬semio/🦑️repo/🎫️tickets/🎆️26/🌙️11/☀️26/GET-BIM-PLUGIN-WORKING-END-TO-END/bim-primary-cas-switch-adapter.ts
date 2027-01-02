import { PrimaryOwnerCasV1 } from "../../🔀️surface-switch/primary-owner-cas.ts";
type Gate<S extends object> = Readonly<{capturePublished(session:S):(()=>boolean)|null}>;
type Receipt = Readonly<{current():boolean}>;
type Binding = Readonly<{cell:PrimaryOwnerCasV1<any,any>;session:object;handle:object;receipt:Receipt;initialGateCurrent:()=>boolean}>;
const bindings = new WeakMap<object,Binding>();
const attempts = new WeakMap<object,object>();
/** 🪪 Acquires the exact successor only while the same gate and retirement admission remain current. */
export function acquirePublishedPrimaryCasV1<S extends object,H extends object>(gate:Gate<S>,session:S,handle:H,receipt:Receipt):boolean {
  const attempt={};attempts.set(gate,attempt);bindings.delete(gate);
  try {const initialGateCurrent=gate.capturePublished(session);if(!initialGateCurrent || !initialGateCurrent())return false;const guardedGate:Gate<S>={capturePublished:value=>{const current=gate.capturePublished(value);return current ? ()=>attempts.get(gate)===attempt && current() : null}};const cell=new PrimaryOwnerCasV1(guardedGate,session,handle);if(!cell.capture(session,handle,receipt) || !initialGateCurrent() || attempts.get(gate)!==attempt)return false;bindings.set(gate,{cell,session,handle,receipt,initialGateCurrent});return true}catch{return false}
}
/** 🔎 Revalidates the live gate and receipt at each read rather than returning an old token. */
export function readPublishedPrimaryCasV1(gate:object):Readonly<{cell:PrimaryOwnerCasV1<any,any>;ticket:object;session:object;handle:object;receipt:Receipt}>|null {
  const binding=bindings.get(gate);if(!binding)return null;
  try {if(!binding.initialGateCurrent())return null;const ticket=binding.cell.capture(binding.session,binding.handle,binding.receipt);return ticket && binding.initialGateCurrent() && bindings.get(gate)===binding ? {...binding,ticket} : null}catch{return null}
}
