# Flow model native defaults

The live document model and retained cut d8cde7a10afc were identical at SHA-256 `00ad6e2e3ce72876eefa4d71700f7b977f200f9b7ed44a1c70546f62f9faed2e`. The real 64a WASIP2 diagnostics reported E0015 for five numeric/boolean helpers and native path-default refusals for named String fields in SynapseSpec and Widget variants.

In `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧱️document-model/🦀️.rs`, the five scalar helpers are now `const fn`; their expressions and values remain unchanged. Named String fields use the existing `default_text` derive contract, which supports the native receiver's paid text path and preserves the previous controlled and ordinary conversion defaults: empty from/to ports, variable name `value`, variable schema `dictionary`, and export format `svg`. Existing serde default helpers remain in place. The newly unused controlled-text macro and its invocations were removed. The other String helpers used by widget construction remain.

The ticket's neutral JSON and SQLite-backed source contract failed before the patch (run 20261228T170402495Z-25569-8gkapm) and passed afterward (20261228T170430289Z-26540-ux5zxa, 15 assertions). Patched source SHA-256 at edit was `b341e5206ca7d2c0674460f450101d118b23d7908cac79038a285b5035ba26c0`. This is a focused source-level check; no Rust compile was run.
