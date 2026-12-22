# Artifact editor catalog check

The dashboard inventory and invocation catalog read the configured publication’s `🚀️playgrounds.json`; this check read that file and project manifests without starting the dashboard. The catalog project is `@semio-tech/s-dev-composition` and publishes through `✏️s/🧑‍💻dev/🧩️catalog/📣️publication`.

A bounded TOML manifest walk across the hub compositions and S plugins found 147 authored editor playground rows. All 147 variants and app identities are in the published 158-entry playground catalog, with no missing or mismatched rows and no manifest parse errors (run 20261221T042852147Z-95615-7qvfh3). The published `🚀️playgrounds.json` and `🎠️playgrounds.json` match exactly; the Rust catalog’s editor identities also match. Each editor row’s crate manifest and declared configuration/contribution paths exist. All 36 artifact namespaces exported by the S stdio dev package appear in editor app IDs.

Raster is present as `raster`, app `s.raster.raster@1/*#editor`, React port 6060 and wgpu port 6160; its authored hub component Cargo manifest declares the same app, variant, ports and contribution path. XLSX, strict and transitional variants are present. This checks the current on-disk publication and authored manifests; it does not prove that the publication receipt is current after concurrent source edits or execute the dashboard.
