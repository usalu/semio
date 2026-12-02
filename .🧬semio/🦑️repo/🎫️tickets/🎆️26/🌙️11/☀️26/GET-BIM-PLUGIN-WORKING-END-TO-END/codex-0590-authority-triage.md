# 0590 Original Effect Authority Refusal

The literal `original effect producer or receipt changed` comes from the shared `invalid()` constructor in `🧰️framework/🔨️modules/🌱️value/🎟️control/📨️reply/🏭️producer-engine/🦀️.rs:8`. The browser materialized component bridge renders the guest failure as `original-turn.native-return-refused: authority (invariant-violated): ...`; this is the native error's wrapper, not proof that the JavaScript receipt was malformed.

The literal covers multiple branches, so the message alone cannot identify the failed invariant:

- `callback_mode` and normal drive: actual producer context source turn versus effect Work source; resident authority ID, active action ID, recorded source and Work action identity; active birth, missing/replaced action or already-finished action.
- Recovery after a finished turn: same authority, active action and source; the original Work proof must be finished and identify the recorded original action, while the current effect uses a distinct successor action and matches the original Work binding.
- Copy-success and success proof/finish: output occupancy, settled/finished/reply state, effect Work binding and source, exact accepted published construction completion, matching construction issuer and action, finished Work proof and recorded copy action.
- Reply and producer handoff: occupied destination or absent reply/slot, unexpected active action/birth, mismatch of authority, source or Work binding, and unfinished or already-finished custody. Insufficient grant usually yields pending rather than this literal.

First capture the earliest failed native operation and its producer/caller path, original and successor Source/Work identities, active authority/action IDs, resident action state, and the precise failing branch before attempting a fix. Preserve the native refusal payload and stage/operation sequence; do not identify a particular branch solely from the top-level text. Browser render preceding the fault only shows that an earlier turn rendered. The earlier paged-presence failure and this refusal may have different causes; the present evidence does not establish a causal link.

The bridge wrapper is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts:135`; actor retained-turn handling is `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts`. Source inspection only; no build or browser was run.
