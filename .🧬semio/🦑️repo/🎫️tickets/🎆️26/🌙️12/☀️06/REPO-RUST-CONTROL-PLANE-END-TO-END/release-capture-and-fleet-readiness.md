# Release capture and fleet readiness

December 17, 2026.

- `repo fleet status --section=sealed --language=en` observed ten sealed snapshots and zero blocked after the host-capacity policy repair. The task, utility and cache-ledger snapshots that previously failed were published. During concurrent live activity a separate command withdrew its staged snapshot with `SQLITE_BUSY` in the sealed retention writer. That gate did not start its command.
- The stable public `repo fleet why-not-ready --json --language=en` returned version 1 and exit 1. Its structured response had 21 workers, with 12 retired, seven in a stage and two without a record. Workers `g1-m03`, `g1-m07`, `g1-m15`, `g1-m17` and `g1-m20` reported a published directory partition without its backing. A new empty lease namespace cannot establish the absence of live holders in the currently mounted namespace.
- The private candidate source capture `20261217T004357637Z-29226-7eqjbz` reached 184,320 copied files and exited 1 in the fixed-storage owner with `Published fixed partition backing is missing (fixed.dir)`. It did not issue a retained digest. A managed Cargo check for this candidate has therefore not started. The official host-capacity test completed successfully on its retained checkout, and the focused retest on the latest live schema also passed.
- The optional installed public smoke now includes a registered Node version query and a live structured fleet check. Its fixture run `20261217T005315279Z-41339-usqqhz` passed. The smoke still needs to run on the next installed generation. See [public qualification audit](installed-promotion-public-gate-audit.md).
- Repo measured critical memory pressure during the capture. The 16 GB machine reported approximately 8 GB of swap and negative admission headroom. New compiler work has not been started ahead of the retained cut and the scheduler's admission.

The macOS build, installed qualification, native Windows and Linux paths, and an eligible fleet worker remain open.
