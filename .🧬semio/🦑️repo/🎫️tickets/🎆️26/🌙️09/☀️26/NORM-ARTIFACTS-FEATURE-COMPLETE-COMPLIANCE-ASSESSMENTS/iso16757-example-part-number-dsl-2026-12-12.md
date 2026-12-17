# ISO16757 example part-number DSL spelling

No-update native run `20261212T071343713Z-32059-m2ew1e` reached its example test and refused the demo DSL with `missing field `functionId``. All three authored example DSLs (`🎬️demo`, `📦️ifc-box`, `🚫️broken`) spell their intrinsic script rule field `function_id`, preserving the nonempty value `partno`. The `PartNumberRule` production value derive explicitly specifies `rename_all_fields = "camelCase"`; the JSON and TypeScript contracts and `🛬️native-syntax/🦀️.rs` use required `functionId`. The existing ticket note `iso16757-type5-sqlite-2026-12-10.md` records that this camelCase alignment was deliberate and witnessed against snake_case alternatives.

The observed spelling mismatch points to a three-asset key-only correction, not removal or optionalization of the rule. Further native parsing and canonical print verification remain required. No ISO asset or source was edited in this audit.
