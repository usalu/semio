# House IFC4 Material Publication and Storey Quantities

December 13, 2026, 07:27 UTC

## Staged paid fixture

- The fixture now captures and orders 77 House material bindings, checks the 52 applicable contained products and all nested roof and circulation parts against the issued graph, and verifies that the complete count agrees with the 15 bootstrap and frame-type bindings. It includes a missing-wall case that must fail before publication. The positive case asserts all 58 material relationship IDs, GlobalIds, material definitions and ordered memberships through row #4226.
- Source proof return values for the frame and wall sweep captures now match the asserted material IDs. Sweep material GUIDs retain the warm `:runN` suffix for a cohort that begins on a later run. The staged regression includes the known first sweep-run identifier and an independent IFC GUID computation.
- The quantity publisher follows the verified material frontier. It stages two authored height quantities, their set and their relation per storey, in source order. The House fixture expects all 16 rows #4227–4242. The independent capture oracle confirms gross and net heights of 2.4, 2.6, 2.8 and 2.7 in order. The publisher is scoped to IFC4.

## Evidence and limits

- IfcOpenShell independently verified the staged material reference vectors and all 58 material GUID preimages against both IFC4 captures. In the same check it verified the four storey sets and related storey IDs. Run `20261213T072739206Z-47926-pz1c26`. [Material reference test](verify-staged-house-material-reference.py) · [Storey quantity reference test](verify-house-storey-quantity-frontier.py)
- The exact source verifier accepted 73 deltas, 138 changed paths and 419 composed paths in `20261213T072659538Z-47343-2pnoqa`. Changed Rust files passed syntax parsing. The [private source index](🗑️generated/bim-canonical-0727.json) has SHA-256 `1638a1bd27b53cea11e539e4f49fe67b161f49d7f77cc9cc863018ed22ac0262`. The retained-cut holder remained alive. Three live preimages still require reconciliation, covering the Cargo lockfile and two OS inference files. The shared checkout was left untouched.
- The local capacity command still fails on the missing `hostAvailableOrFreeBytesV1` export. The fleet read found zero ready or idle workers, and g1-m11 remained at repo-mcp setup. The product workspace build, paid fixture and end-to-end checks remain unrun. The available evidence proves the historical outputs and integrity of the staged source, with no executable acceptance yet.
- Current material admission covers the authored House geometry with resolved material keys and no curtain-wall products. General material omission on issued nested parts still needs a source-scoped exclusion proof. The first wall quantity group follows at #4243–4252. Work has begun on recomputing its geometric quantities from the paid mesh and opening receipts. [Storey frontier research](storey-quantity-frontier-research.md)
