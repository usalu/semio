# Validation and analysis in the editor

The Checks tab shows validation findings by program or affected entry. Entry groups use the shared selection domain, so a pick can be inspected with the same selection as the Spaces register and graph. The tab offers all 20 analysis kinds through the existing localized analysis catalogue and displays the saved summary, findings, metrics and diagnostics. The controls and status text are localized in English and German. Detailed diagnostic messages come from the rules and analysis engines.

Validation and analysis persist separate typed results in local configuration. Running an analysis preserves the last validation result. The UI builds visible rows through bounded tree windows. It still decodes stored result JSON when the tab renders and groups validation diagnostics in memory.

The neutral diagnostic fixture and its independent Ajv and SQLite checks passed under receipt `20261226T214445226Z-47114-3h716l` with two tests and five assertions, including the comparison of action IDs to the Rust schema. Rust formatting parsed the new panel and its editor integration. The mounted panel and local mutation tests still await a native run.
