# XLSX protection compile repair

The focused native run `20261229T155252686Z-33018-c4x74z` compiled the repaired retained command crate, reached XLSX, and stopped before running tests in the number-format crate. The two E0432 errors were unmounted `worksheet_cells_protected` and missing `style_document` at the protection caller.

The Base vocabulary now mounts the authored workbook and worksheet protection reader. The number formatter and cell protection both use one private stylesheet resolver backed by the existing workbook styles relationship lookup. No new structural rule or unsupported protection behavior was introduced.

The independent lxml and openpyxl worksheet-style oracle passed in `20261229T161205361Z-68374-9i93d3`, preserving a default locked cell, an explicitly unlocked cell and all three existing authored apply-protection cases. No Rust execution or browser protection behavior has been verified by that oracle.

The earlier mounted validation run `20261229T155929440Z-41847-f3c7jv` used source `855ee59c0930` from before this repair and was cancelled before its compile reservation. The replacement run `20261229T161132714Z-64540-1ie3ox` issued `sha256:f44fc0847e7152197c33310cf098fa20aa5394ca2fc2ffecfaacd420ae247fb1`. Its three repaired inputs match the live source.

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🦀️.rs` — `e2387e02e5826ee8811b9417b0ac21ab9a2419092dde1e8197523b6d81a3684c`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/🦀️.rs` — `e6b734f8d6a4abc98f8588f342e79b21c466e83bca6cdd5c54087bffdb671cb2`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🔢️number-format/cell-protection.rs` — `de5c576d8f0dee1fe371772e6095c952d5b4078741b5898f86f8d7a1805aa52b`.

The managed replacement Cargo run and browser release are pending.

## Follow-up native correction

Native run `20261229T163950998Z-86956-3p20cr` compiled the shared retained-command dependencies and then found E0255 in Base vocabulary at the same export. The inline workbook structure parser doubled the name exported by the shared workbook protection module. The live repair removes only that redundant inline definition, leaving the shared two-function provider mounted. Vocabulary SHA-256 moved from `e2387e02e5826ee8811b9417b0ac21ab9a2419092dde1e8197523b6d81a3684c` to `e81c8f6f473a46f6b5fbd9fb11d51e038d1e2f29ae73624372d4d49151ca9a7f`. The openpyxl and lxml style and structure oracles passed in `20261229T165840867Z-68623-hpl9eh`. The third native validation compile and the fresh release capture remain pending. Fleet blocker `g1-m11-1027` records this failure.
