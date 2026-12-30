# Authoring and file-pair review

## File-pair import rejects GAEB XML filenames

`✏️s/🔌️plugins/📑️tender/app.ts:2202` identifies a two-file selection exclusively by `.x83` and `.x85` suffixes. GAEB files named `invitation.xml` and `alternative.xml` are accepted individually by the existing import and reference picker, but selecting or dropping those same files together produces “No files were opened”; a mixed `.x83`/`.xml` or `.xml`/`.x85` pair fails too. The UI offers paired selection without warning of this filename restriction. Detect the GAEB phase from content, handling ambiguous or invalid pairs explicitly, and cover XML and mixed-extension selections in `🧪️tests/reference-selection.mjs` for picker, drop, and file launch.

Review was static; no builds or tests were run. No other concrete everyday-use defect was established in the inspected native authoring commands.
