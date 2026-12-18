# Composition Lock Audit

The live `semio-framework-job-context-step` manifest declares `semio-framework-value-native-decoding`, but the composition workspace lock does not list that edge. The native-decoding lock entry already lists `semio-framework-value-retirement`, matching its manifest.

`repo limits '✏️s/🧑‍💻dev/🧩️composition/Cargo.toml' --json` reports six additional stale edges: Generation2D editor to store-preparation, svg-publication, stdio-semio-base and stdio-semio-drawing; Generation3D editor to editor-dispatch; and Flow host session to host-preview-status. These extend beyond the decoder-only repair. The lock was not edited; regenerate the composition lock through the repository Cargo ingress after the installer is available.

After authorization, the seven internal edges were added to existing unique 0.1.0 package rows. The offline locked Cargo resolver `20261217T001312885Z-99820-qssrr1` then identified three additional internal plugin declaration packages. The workspace-only offline update `20261217T001330423Z-1661-evm1pv` added them successfully and reported 109 registry dependencies unchanged. The final locked offline resolver `20261217T001344804Z-2251-tsywgk` passed with zero packages locked. No build was run.
