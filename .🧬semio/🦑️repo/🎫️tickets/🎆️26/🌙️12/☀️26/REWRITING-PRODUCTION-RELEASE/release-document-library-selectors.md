# Release DocumentLibrary selector repair

The release smoke now opens the page-owned library through File → “Documents in this browser…”, selects rows by `data-semio-document-id` and their `data-semio-action` controls, renames with “Apply name”, and closes the library before importing. New-document and row-open transitions wait for the library to unmount before interacting with the next editor. The suite uses the current `data-semio-save-state="saved"` cell rather than the old browser-folder status label. Existing handover and checkpoint logic was preserved.

The contracts were checked against `DocumentLibrary/🪝️shell/🟦️.tsx`, `DocumentLibrary/🟦️.tsx`, its schema and component tests, `DocumentLibrary/💾️save-state/🟦️.tsx`, and the shell document-transfer route. The restored save-cell check is not a revision-specific persistence acknowledgement; the scenarios retain their reload and content assertions.

No release URL was supplied. `repo tools exec --light bun -- test './✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧪️tests/🌐️release/🟦️.ts'` discovered all 14 cases with zero failures and 14 expected skips (run 20261228T043649183Z-67780-noibev). The candidate browser scenarios still require execution.
