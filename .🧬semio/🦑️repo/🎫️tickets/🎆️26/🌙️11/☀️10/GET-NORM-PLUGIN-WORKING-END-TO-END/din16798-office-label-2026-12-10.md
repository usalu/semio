# DIN 16798 Office Label (2026-12-10)

The authored default zone has id `zone-office`, name `Open office`, and floor area 200 m². Its name is editable user data; the room table previously copied it unchanged into German. The room-table display now resolves the exact authored id and name to English `Open office` or German `Großraumbüro` for the group heading, table twin and text alternative. Other ids and renamed zones retain their supplied names; the model, identity and area are untouched.

Changed files under `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/`:
- `🖐️handcrafted/🪟️windows/🏠️room-table/🦀️.rs`
- `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json`
- `✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs`
- `✏️editor/🧪️tests/🖐️handcrafted/🟦️.test.ts`

The fixture gives bilingual expected labels and cases for user renames and unrelated identities; Rust tests check text alternatives and real editor body in both languages and explicitly reject English in the German room-table body. Independent i18next interpolation witness passed (1 test, 2 assertions) using `repo tools exec --light bun -- test` with the witness path. Rust tests were not run because the signed coordinator is active and heavy compilation/cache mutation was prohibited. The witness verifies the expected translations, not the compiled Rust renderer; live replay or the Rust suite is required to establish the actual rendered result.

Follow-up: moved the name resolver to the shared handcrafted windows module and applied it to comfort-chart and ventilation headings and text alternatives. The same fixture now checks alternatives for all three windows, plus both languages of the visible comfort and ventilation headings. These Rust checks remain unrun under the active signed coordinator. Additional changed files: `🖐️handcrafted/🦀️.rs`, `🖐️handcrafted/🪟️windows/🌡️comfort-chart/🦀️.rs`, and `🖐️handcrafted/🪟️windows/🌬️ventilation/🦀️.rs`.

SHA-256 at capture (paths relative to the subset root):

```text
a793a0a6c45d64123d3690acd31d70ac33859f5f62852d1f8e2152977d91d3b8  🖐️handcrafted/🦀️.rs
b6dd286de87465c04e0943d769b6a8c44438c7ae2f64867e9120c5a86a2b8ccf  🖐️handcrafted/🪟️windows/🏠️room-table/🦀️.rs
eb06799d0fb7fc8fffe0e4d1de67b5187d938355649371cf01ad0e48109dceef  🖐️handcrafted/🪟️windows/🌡️comfort-chart/🦀️.rs
c40bc9860fd055db6d368b3dda5fdb11f52675d1306709c16fb67fb6377995aa  🖐️handcrafted/🪟️windows/🌬️ventilation/🦀️.rs
2da1589623d8dcfbd61e476bd1df7be87953f8571f5b03fc1ac35b5b5095fe0d  ✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs
7cc3325be5e6893733979aed99691770e56ec3a0731bf60df4011d7c539b04d6  ✏️editor/🧪️tests/🖐️handcrafted/🔣️.json
f869f0e7ac4e2be7dd93d69be35616398c7bfc24579dbe43f53cb1390eab541a  ✏️editor/🧪️tests/🖐️handcrafted/🟦️.test.ts
```
