import pathlib,difflib,sys,json
B='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(B+rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(a[:60],new.count(a)); new=new.replace(a,b)
    done[B+rel]=(old,new)
edit('🏁️operation-settle/🟦️.ts',[('export const OPERATION_SETTLE_WATCHDOG_MS = 30_000;\n','''export const OPERATION_SETTLE_WATCHDOG_MS = 30_000;

const operationStallWatchers = new Map<number, Set<() => void>>();

/** ⏳️ Calls `stalled` once [`OPERATION_SETTLE_WATCHDOG_MS`] passed in which no watched operation of this instance
 * completed: input queued behind slower work waits for its turn instead of being reported unconfirmed. */
export function watchOperationStallV1(instanceId: number, stalled: () => void): { completed(): void; stop(): void } {
  const watchers = operationStallWatchers.get(instanceId) ?? new Set<() => void>();
  operationStallWatchers.set(instanceId, watchers);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const rearm = (): void => {
    clearTimeout(timer);
    timer = setTimeout(stalled, OPERATION_SETTLE_WATCHDOG_MS);
  };
  const stop = (): void => {
    clearTimeout(timer);
    watchers.delete(rearm);
    if (watchers.size === 0 && operationStallWatchers.get(instanceId) === watchers) operationStallWatchers.delete(instanceId);
  };
  watchers.add(rearm);
  rearm();
  return {
    completed: () => {
      stop();
      for (const other of operationStallWatchers.get(instanceId) ?? []) other();
    },
    stop,
  };
}
''')])
P='🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts'
edit(P,[('typedOperationCancellationActionV1, OPERATION_SETTLE_WATCHDOG_MS, type StartedTypedOperationV1 }','typedOperationCancellationActionV1, watchOperationStallV1, type StartedTypedOperationV1 }'),
 ('            const finish = (value: BrowserActorOperationCompletionV1 | null) => { if (done) return; done = true; clearTimeout(watchdog); clearInterval(ownerCheck); resolve(value); };\n            const watchdog = setTimeout(() => finish(null), OPERATION_SETTLE_WATCHDOG_MS);\n',
  '            const finish = (value: BrowserActorOperationCompletionV1 | null) => { if (done) return; done = true; if (value === null) stall.stop(); else stall.completed(); clearInterval(ownerCheck); resolve(value); };\n            const stall = watchOperationStallV1(targetSession.instanceId, () => finish(null));\n')])
T=B+'🏁️operation-settle/🧪️tests/⏳️queued-input/'
law={"watchdogMs":30000,"cases":[
 {"name":"a lone operation that never completes is reported","operations":[0],"completions":[],"at":30000,"stalled":[0]},
 {"name":"queued input waits while earlier input completes","operations":[0,0,0],"completions":[[20000,0],[45000,1]],"at":74000,"stalled":[]},
 {"name":"silence after progress is reported","operations":[0,0],"completions":[[20000,0]],"at":50000,"stalled":[1]},
 {"name":"another document's progress does not count","operations":[0,1],"completions":[[20000,1]],"at":30000,"stalled":[0]}]}
done[T+'🔣️.json']=('',json.dumps(law)+'\n')
done[T+'🟦️.ts']=('','''/** ⏳️ Input queued behind slower work is unconfirmed only after a whole watchdog period without any completion. */
import { expect, jest, test } from "bun:test";
import { OPERATION_SETTLE_WATCHDOG_MS, watchOperationStallV1 } from "../../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("the watchdog measures silence, not the time one operation waited", () => {
  expect(OPERATION_SETTLE_WATCHDOG_MS).toBe(law.watchdogMs);
  for (const row of law.cases) {
    jest.useFakeTimers();
    const stalled: number[] = [];
    const watches = row.operations.map((instance, index) => watchOperationStallV1(instance, () => stalled.push(index)));
    let now = 0;
    for (const [at, index] of row.completions) {
      jest.advanceTimersByTime(at! - now);
      now = at!;
      watches[index!]!.completed();
    }
    jest.advanceTimersByTime(row.at - now);
    expect([row.name, stalled]).toEqual([row.name, row.stalled]);
    for (const watch of watches) watch.stop();
    jest.useRealTimers();
  }
});
''')
diff=''
for rel,(old,new) in done.items():
    p=pathlib.Path(rel); p.parent.mkdir(parents=True,exist_ok=True); p.write_text(new,encoding='utf-8')
    diff+=''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),('a/'+rel) if old else '/dev/null','b/'+rel))
(pathlib.Path(sys.argv[1])/'queued-input-waits-on-l2n.patch').write_text(diff,encoding='utf-8')
print('ok')
