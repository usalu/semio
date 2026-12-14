# BIM source and build progress at 14:07 UTC, December 13

## Family House IFC4

The private House fixture now reaches the final opening authoring relation, #5339. The staged writer confirms skipped openings through the bound snapshot, advancing a single paid cursor after it confirms the authored opening is a void. It obtains a marker mask by checking all three scoped thermal sources. The Living Room Window emits only the solar marker because the occurrence overrides thermal transmittance and glazing area fraction. The door writer obtains the exact authored FlipHand flag and uses it to write the optional label before the derived marker. The fixture uses compact containment indices after ordinal 15 and retains the prior window or door receipt until its successor publishes.

The independent SQLite oracle passed six gap cases and all eight marker masks in `20261213T140123655Z-60821-a6lfm2`. The IfcOpenShell oracle matched the remaining 15 groups and their authored hosts in both pinned exports in `20261213T140649720Z-62295-a6gpbw`. The complete cold export entry still needs the owned authoring traversal and runtime verification. [Living window and door evidence](house-living-window-and-void-frontier.md)

## IFC2X3 and Stdio

The Basement Bay inner circle, inner trim, closing line and closed composite profile are staged with source-bound predecessor and point receipts. Extrusion, the curved wall row and its next-wall handoff remain. [Spatial export evidence](ifc2x3-spatial-frontier.md)

Stdio now stages funded paged ownership of nested aggregate and typed wrapper frames. It binds a typed wrapper to the exact grammar name and requires paid transfer and the acknowledged source close before a normal pop. A fixture covers nested header rows and a typed IFCLABEL. Integration into the whole-file entity consumer, actual runtime and page-size measurement remain. A wrong null live anchor in the first close-gate manifest was rejected during composition. I corrected that metadata to the verified preimage and preserved the object content unchanged. [Stdio frame evidence](part21-paged-lexical-audit.md)

## Reproducible cut and admission

The verified canonical cut `bim-canonical-1407.json` has SHA `3820d4637a3d5d4a6b9e491ce3bd7b321c5001422c45d75b92c077f8fca4ad39`, 357 ordered stages and 575 composed files. All staged changes remain private to the ticket. Native source verification passed in `20261213T140724011Z-62560-wm5rz0`. Locked build inventory `c9fa03acd6b296a8064c184b459842ff2b8624005c76f4761a4735c995d99470` passed guarded linkage across 577 build inputs in `20261213T140747080Z-62742-042zkn`.

Cargo child `20261213T133146845Z-53127-h76brm` still targets the earlier candidate and reported 1,866 seconds waiting for the full 2,898 MiB admission. The 14:05 process sample showed the filesystem event service at about 2.66 GiB resident and one CPU core. Unprivileged observations establish that the replica watches the worktree and leave the event writer and volume unverified. No system service was stopped, and Rust and runtime acceptance are pending. [Memory attribution evidence](fsevents-replica-memory-attribution.md)
