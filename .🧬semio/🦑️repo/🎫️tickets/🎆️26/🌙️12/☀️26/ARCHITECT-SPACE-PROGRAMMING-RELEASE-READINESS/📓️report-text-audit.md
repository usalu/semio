# Saved report text visibility

Report sections retain authored heading, body and bullet strings, but the window previously clipped every such label to the fixed UI text capacity. The remainder was inaccessible in the report surface. Long section headings now expose an expandable full-heading row; long bodies and bullets expand directly. The shared nested TreeWindows protocol publishes a bounded viewport of UTF-8-safe pages and retains the original strings. Short text keeps the existing single-row presentation. Page splitting preserves the original byte sequence, though the page rows introduce visual line breaks and do not provide a single whole-paragraph copy action. This change does not address clipped report titles.

The language-neutral fixture and JSON schema live alongside the report tests. The Rust test consumes that fixture; the independent Bun test uses Lodash scalar reduction, Buffer byte counts and Ajv schema validation. Bun passed one test with seven assertions. Rustfmt parsed the changed source successfully. The native Rust test and integrated renderer interaction remain unrun because native build admission is occupied. No runtime dependency was introduced.

## Titles and generation navigation

The selected report's oversized title now uses the same expandable UTF-8-safe tree paging. Saved report list labels remain clipped to preserve their direct selection action; selecting one exposes its complete title in report details.

Report generation from another window previously saved a record without selecting or opening a report window. The report window now exposes a localized, windowed Generate report section based on the canonical report-kind picker; rows dispatch the existing typed runReport action with reportKind from the exact invoking report window. Automatic opening when invoked externally remains a framework window-navigation concern and is not claimed here.

The navigation fixture and schema enumerate all 21 existing kinds; the Rust fixture test checks picker and parser parity, and a projected-tree test checks the action payload and title tail. Ajv and Lodash validate the neutral navigation fixture independently. Combined Bun checks passed 2 tests and 11 assertions; rustfmt syntax parsing passed. Rust test execution and integrated window navigation await native admission.

## Accurate generation guidance

The runReport action previously promised to open the result in a report window in every context. Its handler always stores the record but selects it only when the invocation is attached to an exact report window. Updated both localized descriptions to explain that distinction and direct other invocations to Saved reports. Neutral JSON fixture and schema describe the two cases; independent Ajv and Lodash verification passed 1 test / 5 assertions. Rust syntax parsing passed; native fixture execution is pending.

Report entity_ids are historical references; they can be repeated or refer to deleted entities. The shared tree interaction uses each row key as the selected entity ID, whereas indexed window rows need distinct keys. A correct direct source route needs explicit distinct row identity versus selected entity addressing and a stale-reference policy; blindly assigning entity IDs as row keys would alias repeated references. This audit makes no claim that report references are navigable.

## Saved report chooser previews

Saved report chooser rows previously displayed only their titles, making repeated generated reports difficult to distinguish. Each visible row now includes the localized kind, version and available creation timestamp in its description, preserving its selection target and the existing windowed report list. Empty or absent timestamps are omitted. Description text remains subject to UI text capacity; the selected report details remain available.

A neutral JSON fixture covers both locales, present, absent and empty timestamps, and a string version. A Rust fixture test checks the actual formatter, and the projected report test checks that report selection remains present. The independent Ajv/Lodash oracle passed 1 test / 7 assertions; rustfmt parsed the Rust file. Native and integrated renderer tests remain pending.

## Oversized report metadata

Report version and generated-at fields are unrestricted strings in the document schema. The selected report window formerly assembled both into fixed-size UI labels, so an imported oversized value could refuse the entire report surface. Both metadata rows now use the same UTF-8-safe, expandable windowed text projection as report body text. Short values and localized unknown-date labels retain their existing appearance.

A neutral schema/fixture verifies metadata labels with Ajv/Lodash as an independent oracle (1 Bun test, 4 assertions). Added Rust tests consume that fixture and request the second window page of oversized version and date values; Rustfmt parsed the source. Native execution and the integrated renderer remain pending.

## Oversized historical references

Report entity references are unrestricted `EntityId(String)` values. A long imported ID previously reached `ui_label`, whose fixed capacity could fail the entire selected report window. Each visible reference now uses the existing UTF-8-safe expandable text projection; short IDs stay a single row and the report reference remains informational. The new neutral fixture is schema-validated independently with Ajv and checked with Buffer; together with the existing Lodash paging oracle this passed 2 tests/10 assertions (`20261227T073155185Z-1710-wb34xc`). Rustfmt parsed the actual source (`20261227T073204566Z-3198-ljryf4`); the added native actual report projection test remains unrun while native capacity is occupied.
