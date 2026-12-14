# Family House Basin and beds

The paid IFC4 editor now sequences Basin after the entrance ramp and advances Child Bed and Master Bed after the typed Basin checkpoint. Child Bed's override must settle before Master Bed can reuse the Bed type. The staged fixture checks denial before admission, uses source epochs across the three products, checks the issued product and type IDs under a 64-work grant, and requests exact retirement demand for each owner.

- Basin product #2169 and type #2161. IfcOpenShell matched authored labels including the ceramic source, placement, eight mesh points, 12 triangles, Ground Floor containment, and gross and net quantities in both retained captures. Run `20261213T175436100Z-34714-jdxj8m`.
- Child Bed #2182 and Master Bed #2194 share Bed type #2174. IfcOpenShell matched the two names, type, coordinates, and 36 triangle indices per mesh in both retained captures. The IfcOpenShell geometry engine returned zero vertices for the two products. The raw IFC assertions pass, and rendered geometry is still unverified. Run `20261213T175726622Z-35473-zecmbv`.
- Source composition and Rust syntax verification passed for all three products. The combined result covers 597 overlay paths and 586 ordered applications. Run `20261213T175730275Z-35491-3fbdpg`. The funded Rust fixture remains to run.
- The preceding ramp-only native retry verified 595 source files and rebuilt the changed source producers in its guarded overlay. Its Cargo process is awaiting admission on the one-job route. Inner run `20261213T175616564Z-34988-ipfhfm`. The current source was packaged separately to preserve this run and avoid a second compiler load.
- The broker reported 16 GiB physical RAM, approximately 32 GiB swap in use, around 3.8 GiB compressed memory, 3.75 MiB/s swap-out, an approximately 3.2 GiB floor, and 336 MiB headroom. It saw no active managed jobs and one waiting Cargo request. This snapshot confirms the machine was constrained by existing host pressure. The process that originally triggered the application pause remains unverified.
- Installed Stdio still needs a resumable registration seam. The current framework SQLite reconstruction takes a synchronous callback, so it cannot retain the paid model reconstruction frontier. Its private handoff and reader seam are preserved for use by the later framework registration work.

The editor remains staged on this retired worker. The normal application publication path requires more component, relationship and freeze stages. The fresh hosted acceptance, runtime rendering, installed Stdio and IFC2X3 checks remain open.

## Immutable build inputs

- `bim-canonical-1757.json` SHA-256 `a53b92c55505e1614f22f40800fc299a6f350664553147e43f2ca15f8326abe9`
- `bim-canonical-locked-1757.json` SHA-256 `808ab5d1eb9a0af587ce8f85f846a9804a29edc34f6d9d9202f196803f59b577`
- `bim-build-1757` inventory SHA-256 `1f477261de911c0224a72cb8af03f2ce3a0a97660f2ab40dddf771c6caefe903`

## Corrected geometry check

The IfcOpenShell test retained its shape owner and re-ran successfully. Both beds convert to 22 vertices and 36 faces each. The raw nonmanifold edges remain. See [the corrected results](bim-progress-chair-and-wall-band-reuse-1802.md).
