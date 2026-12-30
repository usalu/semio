# Native GAEB phase editors

The Tender component mounts two additional editors under the GAEB artifact kind.

| Phase | Native editor | File extension |
| --- | --- | --- |
| X80 | `s.tender.gaeb@1/x80#editor` | `.x80` |
| X81 | `s.tender.gaeb@1/x81#editor` | `.x81` |
| X82 | `s.tender.gaeb@1/*#editor` | `.x82` |

Each editor displays its phase in English and German and uses the existing Tender position table, preview and revision-checked document editing. The `tender.tendering` document schema remains bound to its Tendering editor. GAEB kind-level lookup still returns the wildcard X82 editor. Natural file import requires the phase of the selected editor. Saving an unchanged source retains its exact bytes. Supported edits produce GAEB DA XML 3.4 in the same phase.

## Verification

The existing descriptor failed check against the neutral profile fixture before regeneration. Cargo compiled the native host component on macOS and all 23 tests passed with the regenerated semantic descriptor pair installed. The native component emitted both descriptors byte for byte on a second pass. The tests cover all registrations, shared codec ownership, foreign-phase refusal in both directions, noncanonical source-byte preservation and opened X80, X81 and X82 documents retaining their phase on save after a price edit.

[Independent verification script](verify-native-profiles.py) reads the mounted command metadata and projects the edited prices with ElementTree. Libxml2 validated the three files against the GAEB publisher’s DA80, DA81 and DA82 3.4 schemas, edition 2026-09. [Codec checks](gaeb-native-phases.md) document the phase-specific field coverage. These checks cover native plugin assembly and codec execution. A mounted desktop session and WASM component execution remain unverified.

The repo component builder and test gate waited for capacity. A locked Cargo test build compiled the Hub Tender package with the repository’s pinned nightly toolchain. The test binary’s descriptor freshness test can regenerate the pair into a scratch directory with `SEMIO_DESCRIBE_EMIT_DIR`. Set `TENDER_PROFILE_TEST_OUTPUT` to an existing scratch directory when running the native phase test to retain edited XML for independent schema validation.

The [development catalog check](render-native-profile-catalog.ts) ran the repository’s renderer and found no changes to published catalog entries. The refreshed receipt and the published catalog both passed the repository’s freshness checks. The renderer reported the same 74 diagnostics outside Tender.
