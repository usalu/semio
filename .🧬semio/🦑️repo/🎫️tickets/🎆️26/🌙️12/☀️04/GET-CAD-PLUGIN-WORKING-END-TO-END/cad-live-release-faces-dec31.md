# Live CAD release sources on December 31

The official CAD React configuration, both held-session catalog modules, and CAD scoped raw export remain present in the live workspace. These changes were made after cut `631bba2bbd27`. The current CAD session and asset suite passed both focused tests in `20261231T160720983Z-55249-cpxhqd`.

The live B-rep source preflight reached 15 files including six solid exchange providers, now including `cylinder.rs`. Its receipt is `20261231T160720952Z-55248-iho0fu`. The STEP geometry entity parsing and retained writer modules exist and differ from the old cut. Its solid builder bytes match the old cut. This review checks source presence and does not attest compilation or the active-line admission rule.

The Hub and four dedicated CAD extension locks differ from the old cut, as do the root and STEP Cargo locks. A subsequent exact production run must capture and validate the new selected lock and source rows. The other managed release Vite artifact belongs to `os-dev:block2d:react` and contains 294 files. No usable CAD output was found in the Vite products directory. Read-only evidence receipts `20261231T160630065Z-52844-jocy7p`, `20261231T160646047Z-53524-q34v5o`, and `20261231T160653200Z-53919-ms6uqp`.
