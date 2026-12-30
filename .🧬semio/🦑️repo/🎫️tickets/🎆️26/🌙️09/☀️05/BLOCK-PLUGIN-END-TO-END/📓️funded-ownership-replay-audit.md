# Funded ownership replay audit

Observed run: `20261230T020133361Z-32956-xmsoji`, log inspected while running. This is a read-only source and log audit; no setup was restarted and no build was run.

## Owner and meaning

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts:813` owns `completeRepositoryDependenciesV1`; line 817 acquires all-scope Bun workspace custody and supplies its recheck to the completion boundary. Line 653 owns `runRepositoryDependencyProducerCompletionV1`; line 586 batches ownership progress. The probe at line 578 shares the progress label, so that label alone does not distinguish probe and completion.

The physical implementation is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️bun/🟨️.cjs:475` (`replayCurrentMembershipV1`). It loops the captured decision frontier on each recheck, increments one cumulative operation count and emits every 64 paths, then rereads manifest bytes and stats the same observations; settled unchanged listings are reused, while unsettled or moved directories are relisted. `withCurrentBunWorkspaceOwnershipV1` at line 656 revalidates at each explicit custody recheck and again on callback completion; `requireCurrentMembershipV1` at line 550 rederives when the frontier moved. The count is therefore cumulative repeated verification, not a count of distinct immutable files or proof that 4.19 million different inputs were processed. These are mutable workspace observations under custody, not inherently immutable data. The log does not reveal the exact identity or change that caused any rederivation.

The log shows sequences around 122,600 frontier visits each, repeatedly separated by manifest reads. For example endpoints are 371,024, 494,014, 617,004 and 739,994. At least one full rederivation follows the frontier ending 1,846,848 and another follows 3,201,792. The last observed frontier ended at 4,189,905. Some of these passes occur around different scope restoration operations; they validate the same retained ownership frontier, not the scope archive contents.

## Current run and completion

The log records restoration for ♻️mit-bestand, 🌎️hub and 🏢️semio-tech. It records 🎓️teaching restore skipped twice, with 28.7/28.4 GiB free versus 44.0 GiB required for publication. A skip does not establish final dependency completion or failure: the producer can take other paths. Observe the managed terminal result and final qualification rather than inferring success from a frontier counter or a restored scope. At inspection the last frontier had completed and the run remained active; the step counter and extraction messages are distinct from the funding counter.

## Future speed, preserving correctness

1. Profile boundary counts and time per replay, lstat batch, relist, manifest read, and progress delivery, with explicit pass number, pass size and changed-path/rederive reason. Current cumulative counts obscure repeated work and progress delivery occurs every 64 paths. Coarsen or time-throttle published progress while retaining frequent cancellation checkpoints and a visible heartbeat; do not treat emitted progress as proof of completed physical stat work, because the advance loop precedes the stat loop.
2. Review producer boundary placement and eliminate provably redundant consecutive rechecks only where no mutation or awaited external action can intervene. Keep final synchronous fencing, authenticated custody, concurrent-edit detection and rederivation semantics. Benchmark and test concurrent edits and cancellation before adoption.
3. Reduce the authenticated frontier through a schema-defined, exact dependency ownership scope or authenticated incremental index only if it preserves negative membership decisions and detects all relevant changes. Never cache based on timestamps alone or drop necessary revalidation. Measure whether batched native metadata calls and controlled concurrency improve the actual platform without weakening the final fence.
4. Investigate store capacity and safe retention/publication policy: the teaching cache restore explicitly lacked required headroom. Avoid deleting live allocations or changing the running setup; size future allocations using measured peak demand and preserve funding/lease invariants.
