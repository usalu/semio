# Typed member release source audit

Read-only inspection at this checkout; no builds, release verification or promotion were run. The available issued Draw component receipt `.cache/b/p/m/browser/release/modules/🖍️draw/🧾️receipt.json` records `wasmSha256=e28c6f76f53451d3a5ac7aeb3fdcad3e6d22d9929d9a15418dbdd60d8f466e92` and `sourceTreeDigest=8ce9203a04bf3b231b78a425314fa7421f09c21886f52ef9c542a4b6051aaa5c`. Its adjacent `🧾️sources.json` records each of these, with digests different from their current live bytes:

| Required source | Issued SHA-256 | Current SHA-256 at inspection |
|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️record/🦀️.rs` | `242498a28770aef5556a925fa6734deb862dc80e446e21aa31ccc579f44024db` | `2f68b7f868cc6e7a94f184a5e077267c38cdb89cd7f759480b05c7cd9c7ed670` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs` | `ab3a2e133facdd0679a566531b512193b0ad762c4dcd3d50e64157677ce171e0` | `5fe9f6f32b3d7796c7d8f946a3391896d2809f36b224e97c7db081f6e5b28cc0` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs` | `2282e50d30f5a885a24ef7848bed48f84571ad6a0b770b2e9ed9d1fb04064cac` | `746d985937add6c15394f8184f4f9c921bf56e01686287a8334bfedd389d69a8` |
| `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/🦀️.rs` | `764c3e6fdf0bf6e85805ab3a83f95c87408f43167f7594a25abfdf81b635f640` | `a44347e22b229f7ca7c0d7be01512e8ff0555bb858731d947fd5062225de87ea` |

These rows show inclusion in the source snapshot roster, not that a linker retained this path or that an ordinary Draw guest invokes the member verifier. The Draw producer selects it, but actual embedded Layout registration is `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔨️modules/🏠️host/🧰️owned/🦀️.rs:86`; that file has no row in this Draw receipt. The Layout guest/release must independently prove its source closure, runtime path, and tests. The receipt is an old issued component, not a fresh successful release verification.

For the existing gate, `verify-pages-inventory-dec28.py:44` validates the source tree digest and, at lines 67–73, compares all recorded Draw-prefixed sources plus explicitly required files, refusing missing required rows. Before this audit, `draw-release-required-sources.json` included the Draw picture cursor and envelope gate, but none of the four above explicitly. Requiring all four protects against absent roster rows as well as stale hashes, especially the three framework paths outside the automatic Draw prefix. The coordinator is updating this policy; this audit does not alter it. The prior `draw-release-source-preflight-audit-dec29.md` explains why matching an issued receipt alone does not establish a current release or runtime behavior.

## Diagnostics and cancellation proof

Draw member verification returns `ValueError::literal(InvalidValue, "drawing member asset content hash mismatch")` in the member producer. The generic opener records `MemberOpenDiagnostic::Decode` on verifier failure and retains the original error in `OriginalTurnFailure`; the existing generic mapping in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🎟️admission/🦀️.rs:24` uses English diagnostic strings. No localization of the new error at the user-visible surface was demonstrated.

The added tests in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️record/🧪️tests/🦀️.rs:103` and `:112` cover refusal before handoff, denial of a verifier turn, and closing upon entry to Verify. The latter does not demonstrate cancellation midway through hashing a multi-chunk asset. Three focused `repo/test_rust` calls timed out at 300 seconds without a test verdict; native compilation, cancellation, failure-retirement accounting, and actual Layout-mounted guest behavior remain unverified. Existing Bun validation passed but does not execute this native opener.
