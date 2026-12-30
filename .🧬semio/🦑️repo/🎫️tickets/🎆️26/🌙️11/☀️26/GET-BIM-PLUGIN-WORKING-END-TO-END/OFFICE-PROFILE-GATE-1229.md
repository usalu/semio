# 🏗️ Office IFC profile-family gate, 29 December 2026

`site/new-parts-1229.mjs ifc` now exports the Office model and IFC, opens that IFC, exports the reopened model, reloads the document, and exports both the saved model and saved IFC. It records the existing diagnostics plus explicit gate failures and exits nonzero if the IFC scenario stops, the independent reader fails, or any assertion fails. Other parts remain diagnostic and retain their existing handling.

The gate checks the Office fixture's 156 beam identities and count in source, reopened model, saved model, and both IFC files; every IFC beam keeps its Tag and GlobalId over the second export. It checks the two fixture canopy IDs individually, including their beam type and family binding, source/reopened/saved axes, and family availability. It deliberately does not compare display names or assume other beams share the canopy profile.

Pinned IfcOpenShell 0.8.4.post1 parses each actual STEP export independently. For the two canopy beams it checks type/family authoring properties and extracts world-space mesh volume, extents, HEA cross-section corners and watertight edge incidence. The expected dimensions and 0.063762 m³ volume come from the existing Office family fixture and independently inspected retained IFC. Those geometric checks are specific to these two fixture elements; they are not a general IFC shape equivalence proof. The actual newly generated IFCs have not yet been inspected.

## Verification

Neutral `site/office-profile-vectors.json` preceded implementation: `20261229T122442882Z-1486-lxwas0` failed because the gate did not yet exist. Final checks:

- `repo tools exec --light node -- <ticket>/site/office-profile-test.mjs`, `20261229T123211028Z-19300-7lxyjl`: `PASS: Office family identity, count, geometry and reload/save vectors; display names may change`. It independently corrupts IDs, counts, family, axes, volume, extent, outline, watertight status and IFC evidence.
- Pinned installed reader verified as metadata and module version 0.8.4.post1 in `20261229T122306267Z-88638-92ngrn`; `office-profile-oracle-test.py`, `20261229T123211023Z-19301-1dokix`, inspected the tracked Office IFC and passed geometry, distorted-body, removed-face, missing-body and duplicate-tag checks.
- The oracle CLI inspected the retained fixture as both inputs in `20261229T123221134Z-19923-52jfbd`, reporting 156 beams in each. Its output was passed to the gate with synthetic model snapshots in `20261229T123227072Z-20125-f6klgt`: `PASS: retained Office IFC evidence agrees with profile gate and rejects changed volume`. Generated fixture output was removed.
- Node syntax check of `new-parts-1229.mjs` passed in `20261229T122946991Z-14105-6buogf`.

The repo's pinned offline uv reader is the default; the initial provisioning probe queued behind ongoing work and was cancelled (`20261229T122002291Z-67467-q244st`). For the existing installed-reader route, set `SEMIO_IFC_READER=installed` and a `PYTHONPATH` resolving the installed pinned package; the oracle refuses a different version. The local verification used the existing workspace Python environment, not a new dependency. Reader failure is a gate failure.

No browser or new IFC artifact was produced. Once the candidate is served, the IFC case must actually run and its fresh `office.ifc`, `office-saved.ifc`, model snapshots and oracle evidence under `🗑️generated/acc1229/parts/<port>/` must pass before the profile fix is claimed.
