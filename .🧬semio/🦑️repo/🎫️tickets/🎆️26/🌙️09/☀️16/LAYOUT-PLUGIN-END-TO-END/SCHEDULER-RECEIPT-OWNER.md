# Scheduler receipt owner

Three conflicting declarations of the receipt inspector and miss formatter blocked strict TypeScript compilation. They were consolidated into one owner using the existing MissProgress schema. Receipt identity, source paths and digests, executable stamps, the required scheduler executable, receipt source digest and each executable self-proof are checked before reuse. Miss diagnostics are closed, bounded records without source paths.

Focused tests passed: three receipt/proof tests and one diagnostic fixture test (19 assertions total). The diagnostic fixture compares against SQLite; its referenced neutral JSON file had been absent and was added. Existing competing fixture expectations were updated to the selected schema. No native build was launched.
