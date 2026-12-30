# Raster frontend source drift before distribution

29 December 2026, 22:38 UTC.

The release started from sealed source `79634c3e3802ffb614e5eeae3edbba9e8438902666949eb07879a9f5f0dc8777`. All 9,308 interface files matched when source capture completed. A repeat at 22:33 found 17 changed paths across 9,310 live files (`20261229T223339836Z-49041-pyq8y9`). The live roster was recorded independently as `17ec98ee47d6e14f47cb1d980b4a9ad1a67dbeb81dbacb41fc0ef578a8855c4c` (`20261229T223454842Z-63858-4gdv6g`), compared with `abad4b43df5107449d0618c510c957f20ca3e40abe1934001cb4ce6b6c81cec0` for the held source. Both digests remain distinct evidence.

- Five paths are the Draw-only source witness, its schema, two builder registrations guarded by Draw/React/release, and its exclusion from portable release metadata. No Raster witness runs through this branch.
- The other paths affect browser actor publication, original-media custody, and mounted document recovery, close and writer behavior. `pickerCustody` is optional in the live result agreement. The new effect verifier accepts its absence, and validates a signed loan against the effect when present.
- The live DocumentLibrary layer now calls `BrowserLibraryV1.copyVersion` and passes `protect` and `subscribePresence`. The library and tab owners do not implement those methods and the component props do not declare the two properties. The call can fail when opening a copy, independently of the Raster binary. See `react-recovery-close-parity-2026-12-29.md`.
- The official `--component-source` applies to the component and session custody. The distribution action resolves its package configuration, Vite root and browser entry from the current workspace. The owned-source Vite plugin applies only to dev serve and explicitly excludes index HTML, public/direct CSS reads and prebundling from its source substitution. Neither command establishes a sealed frontend distribution on its own.

The live roster and current build have not been accepted for staging. The compiler stays active to complete the valid sealed Raster component. A qualifying follow-on must use an exact held frontend bundle or verify a coherent live frontend against that component and run all candidate gates. Any later interface witness has to identify the inputs actually run by Vite.
