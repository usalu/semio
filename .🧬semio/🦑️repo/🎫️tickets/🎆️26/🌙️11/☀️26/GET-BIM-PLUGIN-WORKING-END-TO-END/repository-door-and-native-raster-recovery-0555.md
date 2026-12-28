# Repository command source cluster and native raster recovery

Immutable run 20261227T053419710Z-17337-h3bnum acquired capacity but could not seal a source snapshot after 121 seconds. The source-consistency guard first found a missing packed CAS reader and eventually reported a missing limits judge. Its exact live repo door closure exposed eight missing source owners (20261227T054818564Z-52621-81ec82). The scoped peer restorations supply the missing owners without changing an active lease, store or daemon.

I restored three byte-identical source owners agreed by g1-m01, g1-m02 and g1-server (20261227T055001920Z-56226-oy72dc).

- Cargo lane stamps, 2,510 bytes, SHA-256 `f6fb30491349be6522b1324499477a747c67e598a0a1557ac0fb87ebdd6b1fa2`.
- Cargo unit loss reporting, 3,603 bytes, SHA-256 `9bcfbc05b678e3c4377606c9b3dce172d3713937cbb372ef7722caa6311aa17d`.
- Fleet store read, 2,346 bytes, SHA-256 `a7f9009c252bc981bf6029e49cab407f8195d808bb79ba242b80a10fcae8d517`.

The direct fleet read policy was recovered from the same three peers. The stamp schema already matched their bytes by the time the create-only recovery checked it (20261227T055112104Z-57857-kdrmnf). Stamp selection and loss-object classification matched an independent SQLite model. The isolated temporary-store read preserved stored bytes and returned null for the absent fixture (20261227T055328007Z-61367-v4rx96). There was no read or write to the real fleet store in this test.

The artifact and payload owners passed focused import and gzip/identity checks against Node zlib. See [artifact payload recovery](artifact-payload-recovery-0552.md). The packed reader's neutral vectors and temporary-store generation behavior passed 2/2 with 14 assertions (20261227T054930065Z-55143-7bylyp). The limits judge and references modules were recovered from exact matching peer bytes (20261227T054942125Z-55533-c61ct6).

Combined native Cargo run 20261227T041459314Z-82545-y1c0og compiled through BIM model, geometry and PDF crates, then exited 101 because the raster crate's authored image metadata module was absent. Its source and its test leaf were restored from identical g1-m02 and g1-m03 bytes. The production source SHA-256 is `eb03942a28f0b77c0bde6725c8652bb7559c3db2d9bbf57a3aa5b79e93a7e9c9`. The test module is `81f49c0bf1d985c4b4de5d92851eeb9652365e43b737fb8dcfc98b8905578365`. The immediate retry stopped in `actor-typegen` before spawning Cargo because its current tool imports the missing native image detach census. Its explicit capture reports zero compiled units and exit 2. A new compile is required once that source dependency is present.

Canonical release 20261227T055039362Z-57317-5d7dx6 used the repository's existing sealed tool fallback for the same missing live census. It obtained a 3,305 MB command grant and sealed 208,377 files as `28037579f0f3c6bbedf4dc285e7ed223b641461976b582aa2e2b98402fb9cbf0`. Sealed tool promotion also identified a newly absent native component-product module. The run is being monitored, and that source owner is being recovered from matching authorized peers.
