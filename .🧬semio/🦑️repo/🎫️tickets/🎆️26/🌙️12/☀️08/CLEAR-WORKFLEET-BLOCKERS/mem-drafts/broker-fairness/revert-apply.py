"""Reverses apply.py (flight 88 re-applies it)."""
import os,shutil,sys
ROOT=os.environ.get("SEMIO_ROOT","/Users/ueli/Documents/semio")
DIR=ROOT+"/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/"
DRY=len(sys.argv)>1 and sys.argv[1]=="--dry"
HERE=os.path.dirname(os.path.abspath(__file__))
path=DIR+"🟦️.ts"
s=open(path,encoding="utf-8").read()
def sub(new,old,count=1):
    global s
    assert s.count(old)==count,(old[:70],s.count(old))
    s=s.replace(old,new)
sub('import { cargoRecordedPeakMegabytesV1','import { firstAsksV1 } from "./🥇️first-asks/🟦️.ts";\nimport { cargoRecordedPeakMegabytesV1')
sub('arrival: number; serial?: boolean; heavy?: boolean }>;','arrival: number; firstAskedMs?: number; serial?: boolean; heavy?: boolean }>;')
sub('''/** 🥇️ Waiter priority: longest recorded remaining path first, then the largest predicted peak, then arrival order. */
export function admissionOrderV1<T extends AdmissionWaiterV1>(waiters: readonly T[]): T[] {
  return [...waiters].sort((left, right) => right.remainingMs - left.remainingMs || right.predictedBytes - left.predictedBytes || left.arrival - right.arrival);''','''/** 🥇️ Waiter priority: a unit that already waited `bounds.tempfailMilliseconds` since its first ask (it was refused once and asks again, `firstAskedMs`) goes first, oldest first ask first; every other waiter keeps the longest recorded remaining path, the largest predicted peak, then arrival order.
 * @see ./🧪️tests/🥇️keep-place/🟦️.ts */
export function admissionOrderV1<T extends AdmissionWaiterV1>(waiters: readonly T[], nowMs: number = Date.now(), agedAfterMilliseconds: number = ADMISSION_POLICY_V1.bounds.tempfailMilliseconds): T[] {
  const aged = (waiter: T): boolean => waiter.firstAskedMs !== undefined && nowMs - waiter.firstAskedMs >= agedAfterMilliseconds;
  return [...waiters].sort((left, right) => aged(left) !== aged(right) ? (aged(left) ? -1 : 1) : aged(left) ? left.firstAskedMs! - right.firstAskedMs! || left.arrival - right.arrival : right.remainingMs - left.remainingMs || right.predictedBytes - left.predictedBytes || left.arrival - right.arrival);''')
sub('const ordered = admissionOrderV1([...waiting, candidate]);','const ordered = admissionOrderV1([...waiting, candidate], state.nowMs);')
sub('const ordered = admissionOrderV1(waiting), state = stateNow(frozen);','const ordered = admissionOrderV1(waiting, now()), state = stateNow(frozen);')
sub('ordered = admissionOrderV1(waiting), runningCount = running.size;','ordered = admissionOrderV1(waiting, at), runningCount = running.size;')
sub('type Entry = { serial?: boolean;','type Entry = { firstAskedMs: number; serial?: boolean;')
sub('  const waiting: Entry[] = [], running = new Set<Entry>()','  const firstAsks = firstAsksV1(options.hintDirectory, now, bounds.queueMilliseconds);\n  const waiting: Entry[] = [], running = new Set<Entry>()')
sub('entry = { ...serial ? { serial } : {}, ','entry = { firstAskedMs: firstAsks.take(key), ...serial ? { serial } : {}, ')
sub('        waiting.splice(waiting.indexOf(entry), 1);\n        entry.admittedMs = now();','        waiting.splice(waiting.indexOf(entry), 1);\n        firstAsks.release(entry.key);\n        entry.admittedMs = now();')

import shutil as _sh
if DRY:
    print("dry ok");sys.exit(0)
for rel in ("🥇️first-asks","🧪️tests/🥇️keep-place"):_sh.rmtree(DIR+rel,ignore_errors=True)
open(path,"w",encoding="utf-8").write(s)
print("reverted")
