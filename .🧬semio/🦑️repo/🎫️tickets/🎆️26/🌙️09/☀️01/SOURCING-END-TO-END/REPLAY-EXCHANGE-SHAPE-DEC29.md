# Native replay exchange reconciliation

The live replay wire uses Command { sequence, action }, Action and Reply { sequence, scope, kind }. The exchange now checks that shape, preserving the originating sequence, action kind, operation and generation. Begin replies must retain the issued sequence as operation. Appended counts may not exceed the supplied chunk; the TypeScript client intentionally supports partial acceptance and retries the remaining bytes. Read replies retain the requested offset and maximum count. Existing wire encoding validates the remaining reply bounds before publication.

A language-neutral reply-match fixture drives the native unit test. Independent Ajv validation and fast-json-patch comparison passed all five scoped reply cases. Native compilation and execution remain pending: managed rustfmt attempts were stopped while waiting for capacity to avoid competing with the running native build.

The ordinary replay decoder now exposes is_ready as a read-only observation, without granting its source-bound row or coverage. Its existing neutral-case-driven native test checks the initial state, correspondence with the paid ready loan and cancellation. Native execution remains pending.

## Parent probe cancellation quote

The ingress close path now retains a probe-closing marker. It first quotes and pays a separate cancellation transition, then asks the Store probe for its actual close frontier on the next turn. The Store probe currently exposes cancel without its own physical receipt; the cancellation quote conservatively covers the concrete boxed probe footprint plus the marker, rather than a minimal per-field amount.

The native parent-probe law now tests one-byte-short refusal and a turn funded at the Store's closing demand after cancellation, then continues the existing real probe retirement and paid box release. Native compilation and execution remain pending. The added Store law does not independently exercise the outer ingress marker.
