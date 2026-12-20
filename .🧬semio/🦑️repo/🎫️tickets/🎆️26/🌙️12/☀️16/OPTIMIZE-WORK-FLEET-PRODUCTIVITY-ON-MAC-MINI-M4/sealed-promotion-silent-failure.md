# Sealed promotion that fails with an empty reason

## Symptom
`[implementation] ... cannot be promoted: -`, `(status error; -)`, `did not finish (error)`: the reason slot printed `-` or only a status word.

## Root causes (three separate paths, all lost the cause)
1. Lock bound without snapshot (g1-server, run 20261219T104032971Z-1993-pv27e1, `repo fleet mesh call g1-m21 status`).
   `resolveSealedImplementationV1` (`sealed/📤️promotion/🟦️.ts`): a kernel entry with no snapshot yet waited 10 s of 10 s behind process 97468 (promotion lock), the lock wait returned `undefined`, and the final `throw` hard-coded `rows:"-"` in the text `none`. The text also claims "nothing runs (exit 75)".
2. Thrown (not blocked) failures in the trampoline (`sealed/🚦️trampoline/🟦️.ts`): the reason of a thrown error was printed once, but `currentRefused`, `currentAdopting`, `stageFallback`, `groupUnserved` and `none` only read the blocked-record rows of the failed entry and fell back to `-`/the status word `error`. Workers g1-m06/m16/m17: the real cause was `SEMIO_PUBLICATION_DEFERRED`, "The tooling publication did not get 2048 MB in 300 s and is deferred" (host memory: 5.6 GB available vs 3.3 GB floor with a 6.8 GB `serve` process; nine kernel promotions asked to grow the reservation to 2048 MB). It was printed nine times above, then the summary said `status error; -`.
3. `groupUnserved` printed only the status (`blocked`) although the blocked rows (a missing export `cargoProfileConfigurationV1` in a half-written tree, g1-m06) existed; a stored blocked record with no rows would have printed an empty list.

## Contradiction: failed promotion yet exit 0
The "No sealed snapshot exists yet" line came from a kernel promotion in the `due` batch of a command that is neither `current` nor `stage`. The trampoline only prints that failure (`promotionAccepted=false` matters only for current/stage commands), runs the door snapshot, and the `repo fleet mesh call ... status` itself succeeded (exit 0, JSON status line). The text promised "exit 75", which is true only for the door entry or a current/stage command. Kernel failures now print the new text `kernelFailed`, which states exactly that split.

## Fix
- `🔣️.json` + `🧬️schema/🔣️.json`: new texts `noneWaiting`, `blockedEmpty`, `kernelFailed` (en, de).
- `📤️promotion/🟦️.ts`: the final refusal is `noneWaiting` (entry, holder pid, waited seconds, `promotion-in-flight`), error carries `reason`; empty blocked rows render `blockedEmpty`.
- `🚦️trampoline/🟦️.ts`: `promotionFailureReasonV1` (never empty: rows, else cause, else status), `promotionCauseTextV1` (thrown cause incl. code/name), `failedReason` kept for every thrown failure, `failureShownV1` used by all five texts, kernel failures print `kernelFailed`.
- Test `sealed/🧪️tests/🧾️failure-reason/` (`🔣️.json` vectors, SQL oracle, lock-holder process test, text placeholder checks).

## Not changed
The capacity deferral itself (memory pressure on workers) is environmental and now visible in the summary line; sizing the 2048 MB promotion reservation against the floor is a separate decision.
