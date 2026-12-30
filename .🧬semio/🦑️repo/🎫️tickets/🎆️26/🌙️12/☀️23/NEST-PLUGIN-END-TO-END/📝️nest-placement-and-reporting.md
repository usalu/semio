# Waiting copy placement and reporting

The planar document tree now lists waiting copies within the solver's instance limit. A waiting copy can be selected and placed on a compatible target from the inspector, by number through the place command, or by dragging its corresponding part row. The placement helper rejects a copy already committed in the dispatch snapshot. The new placement event also checks expected absence when applied and its inverse requires the exact placed row, preserving a later edit. The stocked part command still chooses the first available copy when no number is supplied. The planar live view no longer displays the previous best when the current live candidate is empty.

The 3D projection indexes physical target copies once per batch. It preserves sheet identity and first-match behavior with repeated bin keys. The 3D preview also uses the current candidate when it contains zero placements.

The planar saved report also reuses projected shape geometry and counts waiting inventory without materializing a row per copy. The count was checked with a one-billion-copy unplaced catalogue.

The linear report export now uses the linear solver result in JSON and localized text, with the same length and count calculations as the report window. The host-capacity decision module again exports the holder-command description used by the actor type generation path.

The saved 3D viewer and both report formats show SubsetSum volume and its target when the saved layout passes the spatial verifier. Invalid saved layouts omit the volume because the engine calculates full placed solids rather than clipped intersections. The directly compiled spatial engine independently accepted the inside fixture at 6000 mm³ and rejected the outside placement.

The active 3D report now renders publish-time counters and cargo directly. It labels the live candidate separately from the best layout and avoids the saved-layout geometry audit on each solver tick.

## Verification and release

- A Rust harness exercised the actual planar copy enumeration and placement functions through the exact-copy fixture. SQLite independently reproduced copied identity, duplicate refusal and an out-of-range copy number. The full command and drag-binding regressions are authored. The conditional successor also passed an isolated Rust and SQLite race check. Their native execution remains unverified.
- Three.js verified the 3D spatial bin fixture. The isolated 10,000-copy lookup check improved from about 16.4 ms to 1.4 ms on this host. The figure excludes rendering. The focused 3D live-candidate harness reproduced the stale-empty regression before the fix and passed afterward.
- The host-capacity module's direct Bun import passed eight preexisting reference cases. The extracted production linear report calculation, JSON and text serializers, and UI row formatting passed against the compiled linear engine and neutral fixture. Full Rust editor and browser integration remains unverified.
- The native compiler wait was confirmed live. Workspace storage at the last check was 8.41 GiB free, below the previously observed release reserve. No new release was staged into the Pages checkout.

## Current release acceptance

| Requirement | Current evidence |
| --- | --- |
| Named waiting-copy selection and placement | Shared fixture and direct Rust helpers passed. The full action path has native regressions pending. |
| Live target resizing and pinning | Guarded mutations and isolated geometry and publication checks passed. Browser gesture replay remains pending. |
| Linear, planar and volumetric report data | Linear engine and serializers pass the independent report comparison. The spatial saved report distinguishes verified volume from invalid layouts. Native editor and export integration remain pending. |
| Large layouts | Focused planar verification and 3D projection checks passed. No current browser profiling trace is available. |
| Current source in both GitHub Pages routes | The checkout still holds the previous verified release. No current-source release receipt or browser replay is available. |

## Supporting evidence

- [Planar exact-copy check](planar-exact-copy-check.py)
- [Conditional placement check](placement-guard-check.py)
- [3D bin projection and benchmark](spatial-bin-projection.md)
- [3D empty candidate and waiting copy behavior](spatial-pick.md)
- [Linear report exports](linear-report-export.md)
- [Saved volumetric reports](spatial-subset-report.md)
- [Live 3D report](spatial-run-report.md)
- [Resize and 3D waiting-copy contract audit](contract-gate.md)
