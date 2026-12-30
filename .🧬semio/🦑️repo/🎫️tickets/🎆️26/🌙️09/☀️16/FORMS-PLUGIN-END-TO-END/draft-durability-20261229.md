# Forms draft durability, 29 December 2026

## Rehydration defect and repair

Try config splits UTF-8 answer JSON at 49,152 bytes into five fields. Before this change, the retained command continuation and the navigation/submission drain each passed only the first field to the JSON parser. JSON crossing that boundary is incomplete and is rejected as an empty object. After reload, an edit could therefore overwrite the earlier answers; navigation or submission could also operate without them. Both paths now call the same helper that concatenates all five fields before parsing. The existing display path already used the concatenation.

The language-neutral rehydration JSON fixture contains 26,000 two-byte characters and a second answer. The added Rust regression verifies restoration before editing the second answer against serde_json. An independent Bun JSON oracle measured 52,034 bytes split into 49,152 and 2,882 bytes: parsing the first part failed and parsing the joined parts preserved both values. The Rust test and rebuilt browser have not run yet; the coordinator requested no new build while release checks were in flight.

## Remaining short-answer durability gap

Fresh staged-package browser run 20261229T120507447Z-77564-2j6cvj reproduced an empty answer after reload where Momo was expected (journey source forms-journeys/🟦️.ts:394). The earlier 98-case run passed, making this intermittent. This is separate from the multi-part defect.

Source establishes an unprotected interval: set-try-value/🦀️.rs queues the work in process memory and schedules a zero-delay setTryValueStep effect; only the continuation in retained-commands/🦀️.rs emits window-config mutations. The browser IndexedDB adapter commits with strict durability after receiving a transaction, but this does not protect an edit that has not reached that transaction. These facts do not establish which exact stage caused the reproduced loss, nor a fixed 300 ms deadline.

## Remaining size and lifecycle limits

The persisted function strips file contents and retains the old configuration when the whole JSON exceeds ANSWERS_KEPT_BYTES (five 49,152-byte fields less 16). The local-first working state allows up to 960,000 bytes. File contents intentionally require choosing again after reload. Multiple window-config field mutations and durable storage also need atomicity evidence; increasing constants alone would not prove durability.

A clean follow-on is a bounded local draft journal keyed by document and respondent session: durably commit incremental answer events before acknowledging persistence, rehydrate a consistent revision on reload, and surface pending or failed saves. Chunk large values with bounded work and transaction limits, include file bytes or clearly refuse them before acceptance, and use an explicit generation/commit marker so interrupted multi-part writes never restore a mixed version. Verify actual browser reload at each stage, failure and quota handling, independent oracle replay, and the 960,000-byte bound. This requires coordination with the shared browser-store and window ownership contracts; it is not implemented here.

## Immediate input handover follow-up

Forms text fields use blurRetained and emit only a commit on blur or confirmation. InputView formerly recorded pending input in a React effect; a pagehide in the same turn as a change could hand over before the effect ran. Its text and textarea onChange handlers now note the edited value synchronously under the same existing document, window and field key before setting React state. A neutral fixture covers both field kinds; the component regression batches input and pagehide in one React act, before passive effects.

The red and green test-file attempts, 20261229T121436304Z-3440-2yrei2 and 20261229T121513993Z-4950-xlyr38, were not admitted for the 768 MiB capacity grant and were canceled to avoid delaying the coordinated build. They did not execute. Browser verification of a rebuilt package is outstanding.

This only closes the pre-effect handover gap. The existing handover uses localStorage on pagehide, can fail due to storage restrictions, and deletes a recovered entry before the command and its storage commit are acknowledged. The persistent key includes plugin, app, runtime key, window and field; it does not explicitly include account identity. Its cross-account and window identity guarantees need proof before treating it as a durable journal. A process crash before pagehide and interruption after recovery remain unprotected.
