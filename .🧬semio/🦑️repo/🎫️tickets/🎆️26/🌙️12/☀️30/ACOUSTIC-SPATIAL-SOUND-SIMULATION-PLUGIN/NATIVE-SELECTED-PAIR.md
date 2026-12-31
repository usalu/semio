# Native selected-pair audition

The Acoustic headphone window now declares localized source and listener selectors. It keeps stable selected IDs in that window's local configuration and resolves them against the exact room snapshot when rendering the transport. If a selected ID disappears, the transport is unavailable until a valid pair is chosen.

The media contract carries a bounded unsigned 32-bit variant through browser and native submission, retained preparation and the output request. Acoustic uses the upper 16 bits for the source ordinal and the lower 16 bits for the listener ordinal. The same document revision is required at submission. The renderer includes the variant in media resource identity, which separates results for different pairs in the same revision. Stdio playback uses zero. Native room-to-WAV exchange still uses the first pair and remains independent of private window configuration. [Framework handoff](MEDIA-VARIANT-FRAMEWORK.md)

## Verification

- Ajv and the actual TypeScript parser passed 24 language-neutral transport fixtures and explicit unsigned 32-bit bounds `20261231T163440676Z-41909-ue97bu`.
- Seven affected Rust source modules passed syntax parsing `20261231T163512726Z-43516-18dglc`.
- Python's WAV reader independently checked the simulation cursor output for two sources on opposite sides in a shared room. The early-channel energy swapped from 21,362,884 and 3,365,381 to 3,365,381 and 21,362,884 `20261231T163604025Z-45869-n6vt4o`. [Pair waveform test](native-pair-wave-oracle.mjs)
- The linked Acoustic test is authored to compare the retained selected-pair bytes to the simulation renderer, reject out-of-range variants, and refuse a pair absent from the retained snapshot. This test and actual operation replacement in the native shell remain unverified.

The old Hub check terminated with signal 15 after 149 dependency compiler events. A fresh request then reported an absent PSD compression package manifest during path preflight. The authored manifest and Hub lock entries were repaired. Run `20261231T163936409Z-55634-pq40gz` cleared that preflight and is in managed memory admission. [PSD manifest details](psd-compression-manifest.md) There is no verified native plugin build yet. The specular and 3D windows still own separate view state. The browser standalone release is unaffected by this native change.

The editor definition declares both selection actions and now mounts the specular window with its existing retained analysis tool. A native manifest test covers those registrations.

The transport's zero and maximum-u32 wire fixture round trips passed. Full managed transport tests and typechecks did not return results.

The listening window now brings the chosen pair's native geometry and metrics alongside its headphone transport. [Listening window verification](NATIVE-LISTENING-WINDOW.md)
