# XLSX pane source admission

The initial source-cut pane stopped in the native source-admission reader with `process.source.read-bytes-exceeded` while reading the base viewer main source (4,919 physical bytes with 1,919 bytes left in the unit budget). That number was remaining aggregate closure space, not a per-file ceiling. The policy owner is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json`, `storage.sourceBoundary`, whose default is 262,144 active bytes, 32 files and 4,000 active lines. The affected unit is `semio-s-artifact-stdio-xlsx-base`.

A read-only wasm-cfg source-closure audit using the repository source parser measured base at 265,403 bytes / 4,093 lines / 26 files, transitional at 100,922 / 1,618 / 21 and strict at 63,382 / 1,040 / 12. The base editor had mounted the existing independently packaged number-format module directly, duplicating its source in this closure. The editor now uses that existing package as a dependency and reexports its namespace. The same check passes: base 246,102 bytes / 3,849 lines / 23 files; transitional and strict remain unchanged (run 20261221T061224710Z-85276-mpz4fj). The independent closure check does not replace a real component build.

The supported `repo dev playground stdio-xlsx react prototype --source-cut` was restarted in session 56561 after the fix; it is currently waiting for host capacity. The original pane did not reach a listener; its browser journey remains pending.

A wider wasm-cfg audit of 49 library closures initially identified calculation at 447,582 bytes / 8,551 lines / 53 files; vocabulary at 216,331 / 4,256 / 24; and mutations at 285,460 / 4,102 / 31. Exact-unit bounds were adjusted by the main worker without changing defaults. The wider audit now passes all 49 (20261221T061527083Z-90410-eafurw). It approximates compiler cfg and does not replace actual compiler-derived admission.

The number-format crate dependency was synchronized into all seven existing workspace Cargo.lock files containing the base XLSX package. Each lock now has exactly one local package and one dependency edge, with all transitive package identities already present (20261221T062152059Z-3773-sm21fe). The pane’s own compiler preparation remains the authoritative lock validation.


The latest measured calculation closure was 61 Rust files, 489,540 active bytes, and 9,337 active lines. The exact calculation-unit row now allows 72 files, 589,824 bytes, and 11,264 active lines. The aggregate, Unicode width, regex, XML query, and grouped-array additions account for the difference from the earlier cut. All other project limits and platform defaults are unchanged. A source-cut launch that imported the earlier policy needs a fresh process for this row to apply.
