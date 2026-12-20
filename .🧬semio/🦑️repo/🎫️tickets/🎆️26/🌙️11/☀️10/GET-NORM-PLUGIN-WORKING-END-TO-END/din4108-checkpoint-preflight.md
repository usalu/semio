# DIN 4108 selected checkpoint preflight

The test-gated evaluation-work selection now depends only on the exact single unit and a nonempty window. A checkpoint therefore reaches the existing measured scoped producer with checkpoint_resume=false; its factory quote rejects any checkpoint with InvalidValue before admission. Missing windows and unsupported or multiple units still return the fallback route. Production gating is unchanged.

Files: evaluation-work/🦀️.rs; evaluation-work/🧪️tests/🦀️.rs; evaluation-work/🧪️tests/checkpoint-selection.json; evaluation-work/🧪️tests/checkpoint-selection.schema.json, all under ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor.

The language-neutral fixture covers the exact unit, no window, unsupported, absent, and multiple units. Ajv validated the schema and SQLite independently reproduced all five outcomes (repo run 20261220T061406302Z-49437-v6e86y). Rust test selector: selected_request_routes_only_supported_window_and_unit. This tests selection only; a genuine original checkpoint issuer test and native compile remain pending. No heavy build was started.
