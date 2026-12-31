# Native listening window

The native **Listen and analyze** window reuses one source and listener selection for the headphone impulse, the embedded 3D room and sound paths, and an immediate metrics readout. The readout shows direct distance and arrival time, plus broadband and six octave rows for EDT, T20, T30, C50, C80, D50, DRR and centre time. It computes a single pair using the existing image-source and diffuse-tail model. The separate specular analysis window retains its own higher-order run settings.

Missing points withdraw the media resource and preview, and the metrics show an unavailable state. The selected markers and direct path are blue and first reflections are amber. The standalone room viewport still provides a larger 3D view. Reading metrics and drawing the selected scene share one decoded room. Each metrics row has an accessible label pairing the displayed value with its metric and units.

## Verification

- All 85 app and artifact schema tests passed, including Ajv and mathjs validation of a non-first pair fixture (`20261231T164626981Z-78337-5gzlve`).
- The standalone Rust simulation matched that fixture's distance, arrival time and all seven rows (`20261231T164847167Z-86130-z5jchr`). [Rust fixture runner](native-pair-metrics-oracle.mjs)
- The Hub lock audit resolved 397 packages with matching Acoustic entries (`20261231T164626997Z-78336-jzqmhf`).
- The authored linked window regression checks both locales, eight sources and eight listeners with maximum-length IDs, the presence of the preview and metrics, and the native body-node budget. The focused native preview test request stalled and did not produce a result.
- The workspace gateway returned zero entries for the compiled Acoustic catalog. The local native check is still waiting for compiler memory. The fleet build reached worker selection, then stopped because Cargo metadata was interrupted while preparing workspace locks (`20261231T164818987Z-84072-2ybbnq`). The nested scene collector already has a fixture for World3d under a container, but live mixed media and World3d rendering in the Acoustic window remains unverified.

[Selected-pair transport](NATIVE-SELECTED-PAIR.md)

## Selector labels

The listening window wraps the source and listener menus in localized Semio fields. Their label, accessibility name and original change binding carry the same role, even when both point IDs are identical. The UI tree test covers English and German with overlapping IDs. The updated source passed the pinned Rust syntax parser (`20261231T202648980Z-90354-r2co76`). The linked editor test and live desktop rendering still need the native build.
