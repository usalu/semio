# Synthetic Draw release pack verification

The Draw pack probe now writes valid fixture sources for TypeScript, JSON, and HTML. It runs under a shorter ticket-local generated path, checks the 256-character path limit before writing the roster, and compares the complete witnessed source set instead of inferring it from a fixed count of extra inputs.

The probe exercises the real Vite witness collector and packer, the independent Pages inventory verifier, refusal of stale frontend and native bytes, digest-pinned publication into a temporary checkout, and installed-byte verification. The temporary published worker is then exercised with the decoded Draw core stored at its verified address. It serves the admitted decoded bytes, reports a miss after eviction, becomes ready after the core is available again, and repairs the missing offline fallback.

The complete synthetic check passed in `20270101T141109444Z-26674-okteht` with 17 manifest rows. The scoped diff check passed in `20270101T141109455Z-26676-n3skgy`. The test uses a tiny controlled component and a temporary checkout under the ticket. It does not certify the production Draw component or publish into the actual Pages checkout.

The production native build, frontend stage, browser acceptance and local Pages promotion remained live at `20270101T141109443Z-26675-emw2e3`. The Rust regression continued compiling and the actual Pages checkout still served the preview.
