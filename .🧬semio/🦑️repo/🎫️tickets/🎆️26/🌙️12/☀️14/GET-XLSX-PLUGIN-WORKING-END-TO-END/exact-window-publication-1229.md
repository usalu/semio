# Exact-window transient publication

The typed-operation unit exposes a hosted entry accepting a live WindowReadValidator; the original entry passes no validator. An exact window-transient result is refused unless its lease matches the original source and operation, the live host validator accepts it, the captured window and config name the same owner, the config is still current, and the original transient root has not been replaced or overtaken. Existing document revision checks continue to apply. Exact reads keep the captured transient authority and do not refresh it; ordinary emissions retain their existing refresh behavior. The guard covers both Emit and Download ephemeral window lanes. A completion with no window mutation is not blocked by this lane-specific guard.

The original publication retirement law now has separate fixture-driven missing-validator, missing-config, foreign-operation and overtaken-root cases. The validator in this unit law is a test issuer, not the actual surface actor. The source-owned four-row fixture passed independent AJV checking in 20261229T203549847Z-28200-29nno5; a broader ten-row gate table passed in 20261229T203046505Z-41541-go09uq. Pinned rustfmt parsed the unit and test in 20261229T203650890Z-52710-gflmr4. Neither Rust law has been compiled or run. The separate host-owned interaction frontier and SurfaceContexts actor tests are still required before registering or exposing the XLSX picker.

Source SHA-256: publication unit 3197034c4995a32c9a962af8b870a942c251070c7f21b943ca721fe05bf09901; owner law b826a094885b1939a2f02f029523d07b27650159861a1e25183706c2fca4b3a3.


## Completion shape and exposure boundary

The synchronous unit also refuses exact completions containing earlier document/config/draft writes, multiple or incompatible result lanes, non-Notify effects, or successful Downloads. A Notify-only completion remains permitted. Exact exposure is marked only after a WindowTransient Published receipt or successful Notify outbox insertion; already-exposed operations skip later stale document/config checks while their receipts retire. Interaction exposure is owned separately by the async pump.

The source-owned neutral fixture now has seven cases. Its owner law includes missing validator, missing config, foreign operation, transient overtaking, mixed document/window refusal, Notify outbox handoff, and a real WindowTransient commit followed by later window and ordinary document writes before page acknowledgement and retirement. Independent AJV checking passed in 20261229T204755756Z-80831-zn0702. These Rust laws are authored but have not been compiled or run. The real hosted SurfaceContexts fresh/stale and Notify laws are separately owned by the host agent and remain required.

Current SHA-256: publication unit 08788170575bbe82dab5f9a530c37458db6905e1b575858da8ee29d4dec828e1; owner law 884c2aa77d1a7a15b7d784cfea0952f565450bc4035ac72c1d2ac3078d78c137. Both parse under pinned rustfmt in 20261229T204926548Z-84728-1qigm0.
