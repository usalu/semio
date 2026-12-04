# Snapshot Copy Progress Investigation

The native lane refresh logs its entry count in snapshot/⏩️advance/🟦️.ts:292, removes the destination, then calls cloneDirectory at line 297. The source manifest entries are already loaded at line 284; state.files supplies the announced total. The default clone delegates to land/🪟️overlay/🟦️.ts:24–35. On Windows its fallback uses fs.promises.cp with a filter that checks cancellation. The filter runs before copying each entry, and includes directories, so it cannot yield an honest completed manifest-entry count. Linux and macOS use external copy-on-write directory clones with no completion events.

A safe implementation needs a completion-aware clone interface with a progress callback, using the existing manifest as the denominator and counting each included entry only after its successful copy. A Windows fallback would need an explicitly awaited per-entry copy preserving directory creation, file clone mode, symlinks, metadata, cancellation, and cleanup; missing or changing entries and extra non-manifest entries need defined semantics. The callback should feed the existing localized notices through a time throttle, reveal only counts, and emit the final total only on successful clone completion. Existing custom clone ports and directory-clone fast paths require explicit semantics; the latter cannot report per-entry completion without sacrificing the current fast path. Lane refresh still thaws links and rewrites symlinks after cloning, so a clone-complete message must not imply the entire refresh succeeded.

A language-neutral fixture should specify empty, one-entry, multi-entry, failure, and cancellation traces, monotonic counts bounded by total, throttling, and whether the terminal event is emitted. Compare the entry count to an independent third-party tree-copy reference on a small fixture, including directories and links, and verify no success terminal event on failure or cancellation. No changes were made to the copy implementation, and no competing build or native runner restart was attempted.

## Heartbeat implementation

The snapshot run now wraps its existing clone port with a 30-second heartbeat, reporting elapsed seconds and the explicitly planned entry count in English and German. The timer is cleared in a finally block when the clone succeeds, fails, or is canceled. It ends before link thawing and does not report completed copies. The default clone still calls the same landCloneTreeV1 helper.

The focused Bun suite passed five tests, covering the three outcomes, no further simulated timer events after each outcome, both localized messages, and a SQLite timing-vector reference through Python. The existing journal-backed digest lane test also passed. A live 30-second observation remains open until a normal new clone occurs. No build or native runner restart was attempted.

A strict, no-emit TypeScript check of the snapshot entry and its clone advance test suite completed with exit status 0.

The normal Windows native WGPU retry now supplies a live observation of the heartbeat. Its clone log reports the 178,902 planned entries at 30-second intervals through at least 300 seconds. The source copy was still in progress at that sample. Deterministic tests remain the evidence for cleanup on completion, failure and cancellation.
