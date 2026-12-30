# Cargo lane disk ownership audit

The normal Cargo lane owner automatically settles pool bounds on acquisition and release. It preserves live and requested lanes, and admission can wait or refuse when sufficient capacity cannot be made. Under host free-space pressure it claims idle lanes individually and evicts least recently used lanes until the free-space gate is met. Whole-lane eviction retains lanes with unresolved receipt custody, links, unreadable entries, or exceeded scan bounds. Receipt retention publishes and verifies owned receipts before release.

A fixed funded compiler child image cannot be regrown in place; the owner diagnostic says a larger compiler image must be funded anew while idle. The observed 5 GiB free in the compiler image alone does not establish a need for intervention. An admission refusal or unresolved-custody diagnostic is an actionable signal.

`repo cache --help` states that Cargo areas are reported but managed by their owners rather than collected by `repo cache gc`. `repo cache clear` clears the selected tool task cache. No public scoped Cargo lane eviction command was found in the inspected help and owner call sites.

Sources:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`, especially lines 700, 789–851, 909–1023, 1338–1605.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs`, lines 333–351.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`, line 275.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts`, especially pool planning and trimming.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔌️real/🟦️.ts`, `noLaneImageDetailV1`.

This audit was read-only; no build or deletion was performed.

## Fixed compiler child refusal

Run `w2ne9Gu` reported a release final requiring 5,328 MiB against 4,734 MiB free in the fixed compiler image after unneeded units and stale component runs had been reclaimed. The owner diagnostic states the fixed child cannot grow in place.

The supported rebirth route is `SEMIO_COMPILER_CHILD_REBIRTH=waiting` on an eligible compiler-lane command. It queues an exclusive gate, checks holders, content and host funding, retires the funded child and births the quoted child. This is not a cache-preserving cleanup: the child and its published binaries are removed. A read-only policy query (`20261228T182216159Z-39033-bipvwr`) found both the current quote and committed child at 17,072,914,432 filesystem bytes; the undersized-only rebirth decision is therefore `fit` and this switch alone will not enlarge it. A larger valid policy quote and verified preservation or recoverability of child contents would be necessary before considering rebirth.

`repo cache gc` explicitly leaves Cargo owner areas to their owners. `repo cargo --fresh-lane` removes a cold lane after its call but does not expand the fixed compiler image. No supported cache-preserving immediate reclaim or resize was established; no files, processes or images were modified in this review. A fleet worker with sufficient independently admitted storage is a possible fallback only if actually available and matched to the source cut.

## December 28 fixed-volume recovery

The `2124db71c60f` guest runner `w2ne9Gu` attempted a fleet final and returned to local placement. The local product forecast requested 5,328 MiB including the 2,048 MiB reserve, with 4,734 MiB available on the compiler image. Terminal `98030` exited 1 before local Cargo compilation. The retained failure report is read in run `20261228T182103189Z-35636-w7zf2x`. The fixed image and its current birth quote are both 16,282 MiB, so the existing undersized-image rebirth check would keep this placement. Run `20261228T182216159Z-39033-bipvwr`.

The previous failed guest lane `pdeb9b5` belonged to `4b38ae86e934` and recorded 8,156,210,052 logical bytes. It had no live claim and its restart hold ended at 18:23:33.456 UTC. The new failed runner's `p249a08` lane belongs to `2124db71c60f` and was preserved. Runs `20261228T182140228Z-37330-u8536p`, `20261228T182252084Z-40568-322abi` and `20261228T182303065Z-41248-4sflpr`.

At 18:23:35 UTC, the exact old cache lane was reclaimed using repository-owned `removeIdleLaneV1`. Its implementation holds a lane claim, verifies receipt custody and rechecks liveness and restart protection before removal. Free capacity rose from 4,867 to 8,989 MiB. The old lane disappeared and the current lane remained present. Run `20261228T182335484Z-42641-el0du6`. Terminal `8922` retries through the supported `components describe` source-root and published-emitter options with the current hold and verified native receipt. Argument contract inspection run `20261228T182343605Z-42973-yeh0is`.

Terminal `8922` ended at argument validation. The explicit published-emitter option accepts three content digests for a prototype publication. The release route selects the canonical release emitter through its normal owner. The corrected standard command uses only `--snapshot-root` to select `2124db71c60f` and is queued in terminal `92163`. Run `20261228T182521819Z-47511-1k9zpn` confirms the pin contract.

The managed descriptor emitter published from source `1518eb069181`. The independent check matched its complete 4,192-file inventory (67,206,009 bytes), successful 620-artifact receipt and digest `e61405c2ffba9c0fa83b5eb30d7e05f70b58501860004ff8916f7f343b96e884`. The native executable SHA-256 is `1eeaff0ac848fdd474f55a606ad95280a7c03dd6c389cddf358032abe5c403c6`. Run `20261228T190532289Z-96525-kd8dq0`. The compiler volume had 5,338 MiB free before Wasip2 preparation. The completed, unclaimed native scratch lane `q49c8b2` was reclaimed via `removeIdleLaneV1` after confirming its published provenance and preserving the active new Cargo lane. Free capacity increased to 6,808 MiB. The descriptor emitter publication passed the same independent verification after recovery. Runs `20261228T190627691Z-98669-46n78j` and `20261228T190648966Z-99699-ex00fx`.

The latest Wasip2 producer `wxp6bIg` passed source admission and local storage placement after a fleet handoff. It stopped at 881 processed units because `semio_plugin_actor_input_decoder` exceeded the 120-second compiler admission wait. The managed report records zero failed compiler units and classifies Cargo exit 101 as a temporary admission failure. Terminal `66699` automatically started a new pass on the same captured source, retaining 1,612 MiB of finished outputs. Run `20261228T191947871Z-41301-dprtpl` reads the exact broker and retry evidence.

At 19:19 UTC the obsolete guest cache lane `p249a08` for `2124db71c60f` became eligible after its 19:18:48.957 UTC restart hold expired. Its owner reported 7,339,068,461 logical bytes and no claim. The active guest lane `p12d5c3` belongs to `1518eb069181`. Run `20261228T191750557Z-35354-pg47au`. The exact expired lane was reclaimed through the repository's custody-aware `removeIdleLaneV1`, preserving the current lane. Compiler image free capacity increased from 4,803 to 8,514 MiB. Run `20261228T191922483Z-40069-otnnld`.
