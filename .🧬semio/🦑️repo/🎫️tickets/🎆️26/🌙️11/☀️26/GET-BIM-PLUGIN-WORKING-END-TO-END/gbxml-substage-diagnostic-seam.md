# gbXML substage diagnostic seam

This is a ticket-only diagnostic design, not an applied or compiled product patch. The current c04 run continues against its held component. An added producer diagnostic would require a newly compiled component and cannot reveal the state of that running instance.

The smallest useful projection is taken from the actual scalar state, without changing `OriginalGbxml::stage()`: when `OriginalGbxml.stage == 1`, expose `names`, `OriginalNames.next`, and the bound source count already stored in `OriginalNames.source`; when stage is 2, expose `rank`, `Ranked.next`, `Ranked.cursor`, and `plan.materials.len()`. In rank, `(next, cursor)` is lexicographically monotone: a successful publication increments `next` before resetting `cursor`; each paid visit increments `cursor`. The name `next` is monotone and bounded by source count, but an unchanged `next` can still represent paid hashing, table initialization, collision checks or denied funding. Neither cursor is a completion percentage or a proof of a stuck operation. Expose an absent source count as unavailable, not zero.

The product owners are `🚪️io/📤️export/🌿️gbxml/🎟️names/🦀️.rs`, `🎟️document/📇️.rs` and `🎟️document/🦀️.rs`; the mounted caller is `✏️editor/🎮️commands/📤️export-model/🌿️gbxml/🦀️.rs`. The mounted caller already depends on `semio-framework-job`, whose existing `runtime_diagnostics_enabled()` is used by other plugin owners. A concrete diagnostic-only sketch is:

```diff
+    // A small fixed scalar projection; no model identifiers or strings.
+    pub fn diagnostic_cursor(&self) -> Option<(&'static str, usize, usize)> {
+        match self.stage {
+            1 => Some(("names", self.names.diagnostic_next(), 0)),
+            2 => Some(("rank", self.layers.next, self.layers.cursor)),
+            _ => None,
+        }
+    }
```

The `names` accessor needs to be defined in its own module because the cursor is private. Add the source count and rank extent to the projection when implemented. The caller can emit through the existing diagnostics-gated WASI stderr path only at a substage transition or changed coarse cursor milestone, with a fixed maximum number of milestone records per operation and a reserved transition record even if that cap was used. Keep a last-emitted fixed scalar in the already-owned producer; never emit on every unchanged step, and keep the public localized stage unchanged. The sketch is deliberately not a patch claiming complete ownership accounting: adding fields changes the funded concrete producer size and needs an exact test of its constructor/allocation and retirement quote before implementation. The current trace sink and browser guard also need a dedicated capped lane; the existing actor-progress and guest-memory lanes cap before the observation window.

Regression seam: instantiate `OriginalNames` and `Ranked` with their existing paid test harness, feed small neutral source sequences, and assert the actual accessor after denied fuel, successful publication, absent source, rank cursor wrap, stage transition, cancellation and reset. Independently validate a language-neutral event table with Python/SQLite, including thousands of repeated unchanged cursors, changed coarse milestones, zero extent, cap exhaustion, and a rank transition after the cap. Assert monotonicity and a hard event maximum, plus byte-identical exported XML with diagnostics on and off in the mounted test. Do not equate this neutral model with execution of the Rust accessor or with a live guest measurement.

## Quiescence path to observe independently

`retained-command-job/🦀️.rs:605` evaluates `work_demands` before calling the producer. If the present retained grant cannot enter the demand, it consumes fuel and returns without `work.step`; if the original grant itself cannot cover demand, it faults. Once entered, `GbxmlExportWork::progress` returns Pending when fuel did not move and Progress otherwise. A missing mounted inference, output-chunk receipt or later download publication is another distinct boundary. The House runner waits on the page `download` event while clicking the export command; that event requires `CompleteDownload` followed by retained-command publication and host download handling. The available capped trace and one sleeping process sample do not say which boundary is active. The diagnostic should therefore separately record bounded state-transition/refusal facts at existing worker admission and publish seams, rather than infer a rank or name stall solely from an unchanged cursor.
