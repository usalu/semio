from pathlib import Path
from difflib import unified_diff
p=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts')
s=p.read_text();t=s
prepare_old='''  const exclusive = (run, cleanup = false) => {
    const work = sourceTail.then(async () => {
      const guestFault = hostShim.__guestFault();
      if (guestFault !== undefined) throw guestFault;
      const refusal = nativeRefusalError(originalSource.nativeRefusal, refusalDetail);
      if (refusal !== undefined) throw refusal;
      if (contextReady) await succession.advance();
      if (cleanup) originalSource.spendReserve(); else originalSource.requireStock(succession.refusal);
      return run();'''
prepare_new='''  const prepareExclusive = async (cleanup) => {
    const guestFault = hostShim.__guestFault();
    if (guestFault !== undefined) throw guestFault;
    const refusal = nativeRefusalError(originalSource.nativeRefusal, refusalDetail);
    if (refusal !== undefined) throw refusal;
    if (contextReady) await succession.advance();
    if (cleanup) originalSource.spendReserve(); else originalSource.requireStock(succession.refusal);
  };
  const exclusive = (run, cleanup = false) => {
    const work = sourceTail.then(async () => {
      await prepareExclusive(cleanup);
      return run();'''
assert t.count(prepare_old)==1
t=t.replace(prepare_old,prepare_new)
replacements=[('    closeOriginal: async () => {','    closeOriginal: () => {\n      const work = sourceTail.then(async () => {'),('      if (jobsStarted) await fundedJob(undefined, (funds) => funds.close(jobs), true);','      if (jobsStarted) { await prepareExclusive(true); await originalSourceJob(originalSource, (receipt) => originalReturn.receipt(receipt), originalJobWallUs(undefined), (funds) => funds.close(jobs), true); }'),('      let previousCloseWasEmpty = false;\n      for (;;) {','      let previousCloseWasEmpty = false;\n      let closeTurns = 0;\n      for (;;) {\n        if (++closeTurns % 32 === 0) await new Promise((resolve) => setTimeout(resolve, 0));'),('        previousCloseWasEmpty = emptyClose;\n      }\n    },\n    poll:','        previousCloseWasEmpty = emptyClose;\n      }\n      });\n      sourceTail = work.then(() => {}, () => {});\n      return work;\n    },\n    poll:')]
for a,b in replacements:
 assert t.count(a)==1,(a,t.count(a));t=t.replace(a,b)
start=t.index('      const work = sourceTail.then(async () => {\n',t.index('    closeOriginal: () => {'))+len('      const work = sourceTail.then(async () => {\n')
end=t.index('      });\n      sourceTail = work.then',start)
t=t[:start]+''.join('  '+line if line.strip() else line for line in t[start:end].splitlines(keepends=True))+t[end:]
out=Path(__file__).parent/'🗑️generated/close-fairness-candidate.patch';out.write_text(''.join(unified_diff(s.splitlines(keepends=True),t.splitlines(keepends=True),fromfile=str(p),tofile=str(p))));print('candidate patch',out)
