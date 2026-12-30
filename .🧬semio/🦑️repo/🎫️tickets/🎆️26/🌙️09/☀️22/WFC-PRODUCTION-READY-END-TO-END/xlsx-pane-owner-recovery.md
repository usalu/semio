# XLSX worksheet pane recovery

The live worksheet-cells caller and g1-m11/g1-m16 callers matched SHA-256 `16c3df0b934fbd69593e2cadfbb3988d29b378b4b9b562016836e85b9d6f75b9`; m16 lacked the targets. Exact g1-m11 authored files restored:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-cells/pane.rs` — `0cf3c075a4b7f124c6c9bb281459bab8712f355f3ad419a74ca2f219a58c217b`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-cells/pane-test.rs` — `b62cba172e5e8e62bd524b51ac9928744673703c97c1386e94466ece9cc8d827`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-cells/pane-fixture.tsv` — `21fc679a4fe840f493c3025191b46bba11216a2c6b28ee818b58ecb6f610ea74`.

Normalized WASI p2 and Darwin production closure passed 18 records (`20261227T062953547Z-77367-7ilf5b`); cfg(test) passed 26 (`20261227T063103755Z-78746-0d0xvd`). No Rust compilation was run.
