"""🔎 Instrument a generated guest bridge's terminal retirement receipts."""

from pathlib import Path
import sys

original, output = (Path(arg).resolve() for arg in sys.argv[1:])
assert original != output and "🗑️generated" in output.parts
source = original.read_text(encoding="utf-8")
old = '''      let previousCloseWasEmpty = false;
      for (;;) {
        const call = await receiveContext("closeActorContext");'''
new = '''      let previousCloseWasEmpty = false;
      const finalReceipts = [];
      let closeTurns = 0;
      for (;;) {
        const call = await receiveContext("closeActorContext");
        closeTurns += 1;
        finalReceipts.push({ complete: call.complete, blocked: call.blocked, failure: call.failure,
          spent: call.spent, work: call.workUnitsSpent });
        if (finalReceipts.length === 5) finalReceipts.shift();'''
assert source.count(old) == 1
source = source.replace(old, new)
old = '''        if (call.blocked || (emptyClose && previousCloseWasEmpty)) return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: false };'''
new = '''        if (call.blocked || (emptyClose && previousCloseWasEmpty)) {
          console.error("[CLOSE] " + JSON.stringify({ closeTurns, jobsStarted, finalReceipts,
            reason: call.blocked ? "blocked" : "two-empty-replies",
            fuel: originalSource.fuelRemaining, grant: originalSource.retainedRemaining,
            spent: originalSource.physicalSpent, deadline: originalSource.deadlineUs,
            clock: originalSource.operationClockUs(), outstanding: originalSource.outstanding,
            lowWater: originalSource.lowWater }, (_, value) => typeof value === "bigint" ? value.toString() : value));
          return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: false };
        }'''
assert source.count(old) == 1
output.write_text(source.replace(old, new), encoding="utf-8")
