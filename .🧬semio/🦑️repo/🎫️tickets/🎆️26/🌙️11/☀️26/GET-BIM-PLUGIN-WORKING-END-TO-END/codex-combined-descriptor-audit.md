# Combined BIM Descriptor Decision

The standard `components describe bim stdio-bim --profile prototype --facet model --snapshot-sources` accepts both IDs. Both selected components belong to the hub workspace and prototype lean profile group; `componentPassPlanV1` groups them into one Cargo pass, and the driver captures one source snapshot. It prepares each pass serially; the selected packages within that Cargo pass are not guaranteed serial compilation. Jobserver and compiler resource admission still apply.

The shared pass can reuse common dependency work and one emitter, but feature unification and changed unit keys can offset that benefit. It must still link and describe each component. No measured speedup or peak-memory guarantee follows from grouping.

The descriptor stage runs as each component links, and `describeMode: write` settles its authored pair before that component’s subsequent provenance/model stage. The overall run is not an atomic two-component publication: failure can leave one or both pairs changed. Inspect and validate each pair independently, including after failure.

Recommendation: keep the already queued stdio-only owner and run BIM separately. This preserves the stdio queue position and avoids introducing an unmeasured combined closure and possible contention. A combined run is reasonable if a single captured source cut for both is required, but it does not ensure atomic publication.

Evidence: `plugin/🖨️describe/🧩️component-stage/🟦️.ts` argument parser; `plugin/🏗️build/🧩️driver-stages/🟦️.ts` lines 57–74, 240–250, 297–308; `repo/⚡️caching/🦀️cargo/🟦️.ts` component pass planner; build mode Rust profile schema prototype lean component list. This is source inspection only; no build was started.
