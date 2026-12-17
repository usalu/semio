# Fleet Readiness JSON

The installed command advertised `--json` for `repo fleet why-not-ready` but emitted worker prose. Parsing stdout as JSON failed. The readiness check reported no ready worker, so release and terminal verification stayed on the local native toolchain.

The command now writes one versioned JSON document when requested. Each worker carries its origin, blocker kind and both translations. The exit contract remains 0 for an entirely ready selection, 1 for a selection with blockers, and 2 when no worker can be resolved. JSON reports a stable error code on an exit 2. Text mode renders translations from the same single read of the worker records.

A Rust route now serves the same observer from the native entrypoint. It uses the existing bounded store reader, the authored bilingual messages, and the repository's JavaScript-compatible regex library. The observer remains read-only. An elapsed store read returns `store-unavailable` with exit 2.

The three focused Bun tests passed with 44 assertions. Python reproduced the blocker decisions and translations, and Ajv validated the JSON reports against the authored schema. A live run through the source fleet command dispatcher, using the normal stdout writer, produced valid JSON with 21 workers, zero ready workers, and exit 1. This was a source-dispatch verification pending activation of a current installed generation.

The exact native readiness core passed three Rust tests covering 13 independent Python-generated decisions and translations. The combined release smoke test is prepared for six JSON outcomes and three text outcomes against an isolated machine state and store. The pinned compiler linked the exact fleet command from the live worktree against the release lane’s reader, identity, machine-state, and launcher libraries. The standalone command passed all nine arguments-to-output cases. The probe isolated the unrelated capacity and scheduler status ports. Full binary qualification is pending the held artifact.

The readiness route uses the existing fleet identity validator for the registered machine and group before giving the machine store precedence over `SEMIO_STORE_ROOT`. The isolated smoke now covers both valid registration precedence and invalid registration fallback.

The native notice resolver uses the embedded authored language protocol. It selects a language from the explicit flag or environment and emits both translations when neither source chooses one, matching the TypeScript notice without consulting the operating system.

Verification runs include the native readiness core `20261216T032001485Z-10983-lo0afr`, the TypeScript identity and notice oracle `20261216T032355513Z-17147-29sctv`, and the native command probe `20261216T033527671Z-32651-5f6xof`.

At 04:32 UTC the public installed JSON inspection still found zero ready of 21 registered workers (`20261216T043201749Z-22560-jphian`). The blocker distribution was 13 retired, four working in setup stages, two with no readiness record and two under memory protection. The independent installed generation passed JSON, then emitted both lines in a single-language text fixture. The newer exact Rust route passed the single-language fixture in its isolated command probe. Local fallback remains the route for release qualification.

The public live report exposed a second issue: the final setup stage showed 6/5. The sidecar writes its selected stage as a one-based ordinal, so both renderers now use that value directly. The readiness schema documents zero as the unselected sentinel. The new final-stage case failed before the change (`20261216T045217034Z-61892-lox488`) and passed after it in English and German. The full TypeScript, Python and Ajv suite passed three tests and 60 assertions (`20261216T045305553Z-63130-gjmqwd`). This source correction followed the current frozen cut.

The live 1-based setup-stage correction passed all three latest Rust readiness tests using the real frozen dashboard fleet renderer and repository-pinned LLVM22 linker (`20261216T053445380Z-36138-3x9kq2`). The bilingual cases include absent, active, final and invalid stage ordinals. The frozen frontend predates this source-only correction.
