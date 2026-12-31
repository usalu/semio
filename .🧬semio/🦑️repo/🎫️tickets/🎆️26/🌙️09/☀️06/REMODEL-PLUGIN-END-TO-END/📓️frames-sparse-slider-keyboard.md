# Frames sparse-index keyboard navigation

Frames previously exposed the source frame index directly as a step-one slider. With frame IDs 3 and 10, an arrow from 3 requested 4; the displayed-frame fallback selected 3, so a controlled rerender returned the slider to 3. Repeated arrows could not reach 10.

The slider now presents consecutive positions in the stream. Its existing cursor command carries an optional typed frame ordinal when invoked by that slider; the retained command resolves that ordinal against the selected current stream and writes the actual frame index into the window and shared transient cursor. Gallery and other exact-ID callers continue to send actual indices. A stale stream or ordinal is refused rather than selecting a different photo. The ordinal is not persisted in the frame cursor.

The language-neutral fixture covers sparse and dense streams, forward and reverse moves, and endpoints. Ajv validated the fixture and Lodash independently reproduced all five expected identities. The production Rust law checks the displayed slider position and bounds, action marker, exact resolver and out-of-range refusal; the existing action-decoding fixture now covers ordinal input. Rust compilation and a browser interaction have not been run for this change; the coordinator's current compiler may have captured the previous source, so a fresh coordinated check remains necessary.

## Candidate browser assertion

The fresh-candidate `📜️shot-workspace.mjs --save-fresh-reconstruction` journey now opens the real 24-photo sample and drives the named Frame slider with Home, ArrowRight, End and ArrowLeft. Each turn waits for the published value and verifies the selected gallery photo, including the first and last actual photos. The standard sample uses dense indices, so this is not browser proof of sparse indices; the existing neutral sparse fixture supplies that boundary. The harness passed `node --check` through repo, and Ajv/Lodash again passed the five neutral cases. No browser or Cargo run was started.
