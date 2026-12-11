# EN 1993 Case Row Evaluation

The catalogue test exercises an authored shared `CaseRow` through the EN 1993 plate evaluator: doubling its pressure doubles calculated stress, the result addresses the row by ID, and removing pressure produces a not-applicable result. This checks the existing case-row conversion and evaluator only; EN 1993 documents still do not persist or route design cases.

The full implementation requires coordinated changes to the snapshot and all schema facets, document records and SQLite, diff and semantic mutations, inference scopes and incremental dependency units, editor routing, and round-trip fixtures. EN 1992 and EN 1996 use the shared `CaseRow` and `CaseRowDelta` for this path. Adding only a model field would risk losing data through unmodified serialization paths.

Verification: `repo test-file` for the catalogue unit suite did not return after more than 40 seconds and was cancelled; there is no test result.
