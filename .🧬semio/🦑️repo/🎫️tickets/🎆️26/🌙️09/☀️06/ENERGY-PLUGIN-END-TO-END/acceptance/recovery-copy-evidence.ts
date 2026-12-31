import type {RecoverySnapshot} from "./recovery-copy-checkpoint.ts";

/** 🧾️ Requires a separate copy of the exact prior bytes and an unchanged source head and prior. */
export function recoveryCopyEvidence(before:RecoverySnapshot,after:RecoverySnapshot,copy:RecoverySnapshot):boolean{
 const same=(a:unknown,b:unknown)=>JSON.stringify(a)===JSON.stringify(b);
 return before.previous!==null&&before.previous.revision<before.head.revision&&before.id.length>0&&copy.id.length>0&&before.id===after.id&&copy.id!==before.id&&same(before,after)&&copy.head.revision===1&&copy.head.bytes===before.previous.bytes&&copy.head.hash===before.previous.hash&&same(copy.references,before.references);
}
