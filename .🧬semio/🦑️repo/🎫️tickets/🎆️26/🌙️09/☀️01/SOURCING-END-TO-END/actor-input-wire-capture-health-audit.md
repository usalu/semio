# Actor Input Wire Capture and Replica Health Audit

Read-only 2026-12-11. The live `🎟️context/🌉️call/📥️input/🦀️.rs` imports command_page_poll and wake_poll. The live `📡️wire/🦀️.rs` exports both; their source files and dedicated wake/page fixture test are present. The wire package is `semio-plugin-actor-input-wire`; its individual modules include their language-agnostic fixture JSON. No build was run.

Both retained roots 3739b7d52d6d and 283f3c11863f are internally older for this pair: the caller imports neither module, the wire root exports neither, and the added files and test are absent. An E0432 naming the new imports therefore requires a build combining a newer caller with an older wire crate; it does not demonstrate that either observed retained root is internally inconsistent. A fresh coherent source capture containing all owners and corresponding lock is necessary for a meaningful rerun.

At 03:08:41 UTC g1-m06 attestation was fresh and sync true but incoming queue was 752153; its own head remained Dec 8, segment 140 byte 586994, with m19 at segment 0 byte 227 and m03 at segment 113 byte 0. Health recorded blocked publish lag. A fresh heartbeat and sync flag therefore do not establish publication or convergence.
