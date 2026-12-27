# Stdio family catalog

The selected catalog validates artifact dependencies as a complete roster. Current app families depend on the headless `stdio` codec and definition owner; changing codec ownership requires explicit cross-plugin dependencies instead of treating a filtered roster as self-contained. The composition owner roster is the source of truth for deployable app families and their tags.

The existing `stdio-bim` and `stdio-semio` guests already host the IFC and Semio runtimes. Their identities must be reconciled with family ownership during producer decomposition. The existing native catalog commitment and native codec receipt projection assume one `stdio` owner and must be revised together with guest publication and admission.

| Group tag | Authored stdio members |
| --- | --- |
| `stdio` | All 13 stdio plugins |
| `spreadsheets` | `stdio-office` |
| `video` | `stdio-video` |
| `semio-artifacts` | `stdio-semio` |
| `3d-artifacts` | `stdio-bim`, `stdio-cad`, `stdio-mesh` |

The Semio artifact definition declares dependencies on most selected formats. Consequently its transitive prerequisite set is broad under the current artifact contract.

The registry factory-shards facility describes physical Cargo guest packages and app factory identities with one codec owner. It does not describe independently selectable artifact families or cross-family dependencies.

The smallest native-codec partition starts with AVI and MP4. Their composition contributions need a native factory owner in addition to the app owner. The composition generator must select disjoint owner rosters and feed each one to the native catalog projection with the authenticated provider ID and component package ID. The projection currently admits exactly the full `stdio/native-codecs/v1` closure. The trusted stdio publication and native-openable provider both enforce that same identity and bijection.

A video owner must register its native artifact kinds and catalog commitment while the shared component drops those native factories. Receipt validation must admit the exact video subset and the remaining stdio subset. Existing native open-target routing already resolves a host's exact codec owner or one declared dependency. Definition dependencies between artifacts still need to close across the published owners. Publish the new video guest, shared guest, descriptors and owner-specific receipt catalog together so a host can admit the complete generation.

The composition schema now requires an explicit owner on each native factory. The provider generator selects exact receipts by owner and emits the existing provider envelope. The 35 production factories still select `stdio`. The portable contract check passed 31 cases against Ajv, and projecting the production owners reproduced the checked-in stdio provider file byte for byte.

The portable composition ownership and tag law passed with Ajv validation and 38 assertions. Rust guest verification was queued behind machine capacity. The semantic JSON and packed descriptor must be regenerated as a pair after all producer changes.

Native video receipt derivation is available as a prospective owner partition. Existing composition metadata, the `stdio` guest, and its committed native catalog still own the video factories; they must transition together with owner-specific projection validation and regenerated descriptor pairs before the new provider is admitted.

The catalog input generator and decoder now use a closed multi-provider bundle with artifact-authored factory-owner claims. The decoder checks provider identity, exact receipt coverage, and schema-owned codec fields, and emits only the local provider's codec rows. A synthetic Rust crossover test and independent Ajv schema check were added; their repository test and typecheck calls timed out under capacity contention. The earlier portable owner-receipt model passed independently.

The catalog tests now derive runtime hosts and receipt ownership from the authored roster, aggregate per-owner projections, and keep the base commitment limited to its own codecs. Base-only mutation cases accommodate a single remaining codec; LAS and text codec tests resolve receipts across owners. The targeted catalog Rust test timed out before producing compiler diagnostics; the combined test run was still queued at handoff.
