# Native Query Routing Check

The isolated test extracts the current `PAIR_KIND`, `PAIR_SCHEMA`, and `requires_protected_original_query` method directly from `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🗜️guest-codec/native-query.rs`, compiles the method using pinned nightly Rust, and obtains the actual editor kind, schema, and dialect from the committed Layout component descriptor.

On 2026-12-10, all four assertions passed:

| Kind | Schema | Protected route |
| --- | --- | --- |
| `2d.layout` | `layout.layout` | yes |
| `s.layout.layout` | `layout.layout` | no |
| `2d.layout` | `other.schema` | no |
| `2d.other` | `layout.layout` | no |

The editor's app-level kind participates in trusted bootstrap selection even though the plugin-level kind array is empty. Adding a plugin-level duplicate is harmful: descriptor open-target matching switches to matching the app dialect against that kind ID, and the two Layout values differ.

Run from repository root with `SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/native-query-routing-test.cjs`. This checks the actual extracted routing predicate and descriptor values, not compilation of the full Hub or a signed socket integration. The independent language-agnostic query-frame oracle is recorded in `native-query-frame-test-2026-12-10.md`; no independent third-party schema validator was run for this predicate.
