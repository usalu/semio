# House IFC4 Attic Wall Quantities and Local Build Admission

December 13, 2026, 07:40 UTC

## Product progress

The staged paid House fixture now passes four source-scoped wall quantity owners into a sequential publisher after the storey quantities. It asserts the 40 quantity, set and relationship rows #4243–4282 for walls #503, #529, #553 and #572. The two gable walls capture the roof grid while the uncut mesh still owns it. The two constant-profile walls borrow the completed swept witness. The publisher validates each wall's occurrence, source lease, finite scalar values, immediate predecessor, emitted row and actual references. Storeys and walls share the scalar and rooted row donors.

IfcOpenShell independently recovered the 32 expected quantities from the two historical IFC files. The check measures the axis, footprint and height, integrates the gable elevation over the axis and computes closed-mesh volume or extruded volume. It also checks each set's ordered scalar list and its exact relationship to the wall. Run `20261213T074028593Z-50806-l2uwsn`. The current Rust passed syntax parsing and remains uncompiled. [Geometry and quantity test](verify-house-first-wall-quantities-geometry.py)

The [private source index](🗑️generated/bim-canonical-0740.json) has SHA-256 `a69fa551a1f7089b4be8a61739e5e356d1b7409c599c2a5b3815ce66f1c78873`. The content verifier accepted 76 deltas, 141 changed paths and 420 composed paths in `20261213T074009740Z-50485-rks9t5`. Three live preimages still need reconciliation, covering the Cargo lockfile and two OS inference files. The shared checkout was left untouched.

## Local build and Warden

Physical storage recovered to about 24.1 GiB available. The normal Repo CLI and MCP capacity commands still fail when linking the obsolete `hostAvailableOrFreeBytesV1` import. The pinned diagnostic then found a second rollout mismatch: the live Warden policy and its consumer expect `memorySwapHardV1`, while the pressure module lacks the export.

A content-addressed private repair restores the live policy's hard swap rule for warning or critical OS pressure, and includes the condition in the active-pressure and shortage classifiers. The diagnostic uses the exact current authored policy, including its 100% hard threshold. Seven TypeScript cases passed, with matching independent SQLite decisions. The repair remains undeployed. Runs `20261213T073201370Z-48728-14qulk` and `20261213T073253159Z-48918-bw7fm8`. Repair stage manifest SHA-256 `5ab670c7529125b51769e51600b14cc7f4073514ada5856e6851970ae00f4b50`. 

The read-only capacity diagnostic at 07:40 measured 6,808 MiB available RAM, 29,910 MiB swap in use, normal instantaneous OS pressure, and 256 MiB evaluated build headroom after the interactive floor and backing adjustment. It identified no active grants or waiters. The measured headroom remains below the one-job Cargo floor. The fleet recheck found zero ready workers. No compiler was started and the old local publisher was not restarted. Run `20261213T074036722Z-50901-p06veu`.

The next source groups are the curved Basement Bay and the first wall with opening deductions. Their source censuses are in progress. The workspace compile and fresh hosted, WASM, registered Stdio, WGPU, paid production House and same-run IFC–BCF acceptance remain open.
