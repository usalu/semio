# Worksheet name validation at mutation admission

The editor, sheet-slot minting, and authored worksheet insertion and rename now use one policy. Direct and replayed authored insertions check the current workbook before publishing, so a name collision introduced after slot creation does not enter the workbook. Renames compare case-insensitively against other worksheets and permit a case-only change of the selected sheet. Exact unchanged names are a no-op. The interactive editor maps known refusals to the session language and uses the fault code without a locale.

The rename planner checks that the original name would also remain legal when restoring it. Consequently a sheet with a malformed or duplicate pre-existing name cannot be renamed through this reversible operation. The typed forward event and its inverse share the same validation rules. Removal's exact restoration path still uses the stored sheet slot.

The neutral fixture includes 12 cases at each of the insertion and rename boundaries. The production Rust policy matched all 24 cases in isolation, and independent XlsxWriter, openpyxl, and lxml checks agreed with the applicable cases. Two fixture entries apply the existing editor-specific whitespace and UTF-16 limits directly. The registered full mutation law also covers successful rename undo and rejects an insertion that raced against a newly claimed name. It received 256 MB during admission and was still waiting for a 2,048 MB tooling promotion grant, so the full mutation behavior and mounted workbook remain unverified.

[Native policy probe](./worksheet-name-policy-native.py) · [Independent policy oracle](./worksheet-name-policy-oracle.py)
