# PDF owner graph metadata baseline

The ticket-only `pdf-owner-graph-check.mjs` reads the existing variant authority, generated plugin/playground catalog, PDF descriptor, native provider receipts and authored/generated native catalogs. It invokes the same repository `runtimeComponentClosure` function used by the static PDF site to derive its owner closure. Run from repository root:

`repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/pdf-owner-graph-check.mjs' --check`

Use `--snapshot` to print the current observed graph, or `--selftest` to check detection of a synthetic owner and app change. The preserved baseline is `pdf-owner-graph-baseline.json`. It contains no document content. Comparison exits 1 with field-level old/new values on a graph or identity change, and exits 2 on unreadable metadata; do not silently replace the baseline when investigating an m11 split.

The present closure is `stdio → stdio-pdf`, and the target application and artifact are `s.stdio.pdf@1.7/*#editor` and `s.stdio.pdf`. The native PDF factories are `stdio.native.pdf.v1` and `stdio.native.pdf17.v1`, owned by provider `stdio/native-codecs/v1`. The check compares PDF factory identities, protocol and pack hashes with both native catalogs. It validates metadata agreement and graph stability only: it does not regenerate the catalog, prove current build provenance, inspect a built component, or approve any staging route. A changed graph requires reviewing the new authority and closure before selecting staging.

Validation: `--check` passed against this baseline and `--selftest` detected synthetic changes on 2026-12-26. No product files or release scripts were changed.

## Before/after comparison

From the source root to inspect, run the ticket checker with Bun and `--snapshot-v2 before.json`; it writes a new file under this ticket's `🗑️generated` and refuses to overwrite an existing one. Repeat for the assembly source as `after.json`. Use `--compare <absolute-before-path> <absolute-after-path>` from a source root; it reports field-level drift and exits 1 on changes, 2 on invalid or unreadable input. When inspecting a held cut, invoke the ticket script by absolute path with that cut as working directory.

The snapshot preserves ordered runtime closure IDs and descriptor app IDs, the declared app route, variant authority, playground, codec catalog and selected composition owners. It records the prototype manifest's package, lib, explicitly declared features and dependencies, including dependency feature declarations. It detects a changed owner root, route, order or declared features without inventing a runtime tag. It does not resolve Cargo's effective unified features or transitive graph, capture arbitrary source bytes, authenticate the snapshot against a Cargo receipt, or guarantee an atomic snapshot of a mutable checkout. For a release gate, take the before snapshot from the same immutable held source as the capture, associate it with the authenticated capture receipt, take the after snapshot from the source actually used for assembly, and separately validate artifact digest and provenance. The two 23:12 test snapshots are point-in-time live observations, not Rel13 capture evidence. The checker is ticket-only and is not wired into the live release runner.

`pdf-owner-graph-compare-vectors.json` holds neutral positive and negative ordered-owner, route, path, feature and dependency vectors. `pdf-owner-graph-compare.test.mjs` checks the comparator against the independently implemented Python structural-equality oracle and checks invalid inputs. Both tests passed on 2026-12-26; two independently read current snapshots compared equal.
