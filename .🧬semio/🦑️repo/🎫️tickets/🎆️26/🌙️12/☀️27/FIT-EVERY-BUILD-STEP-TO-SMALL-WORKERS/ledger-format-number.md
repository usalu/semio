# Do not raise the ledger's format number now

28 December 2026, by reading; nothing was tried on a machine. The red test: `🪤️foreign-row`, "a change of the grant definition raises the format identity".

## What changed

`Grant` changed twice under the same number 10 (first seen in the archive on 20 and 21 December): the optional field `footprintUnknown` with its condition, and the new value `lent` of `priority`. The recorded fingerprint is the one of 19 December.

**Harmless today:** a reader that does not know the new parts takes such a row as `invalid`, not as `newer`, and counts it like a foreign row. It refuses nobody.

## What raising it to 11 would do now

1. Every running process with an older text refuses every admission as soon as one row of format 11 lies in the ledger of its machine (`🎫️gate/🟦️.ts:531` on live). That is the fault of g1-m03, on every machine.
2. The native `repo` program refuses the same way (`⌨️command/🏃️run/🦀️.rs:199`) and has no repaired version in use.
3. The native program also compares the schema of the checkout with its own (`⌨️command/📜️contract/🦀️.rs`); its tests treat a raised number as a definite mismatch, so it would count as outdated everywhere.

## When it may be raised

All three: `capacity-newer-row-stage` has landed; the processes started before it have ended on every machine; a native program with `capacity-newer-row-native` is in use on every machine.

## Better rule, for then

The test demands a new number for ANY change. Proposal: an optional addition gets a new fingerprint under the same number; only a changed meaning of an existing field raises it. The native side has this distinction already (`schema_holds`, additive optional properties do not count). A new value of an existing list, such as `lent`, needs a decision of its own.

Until then the test stays red on purpose. Nobody should turn it green by raising the number or by recording the new fingerprint without the new rule.
