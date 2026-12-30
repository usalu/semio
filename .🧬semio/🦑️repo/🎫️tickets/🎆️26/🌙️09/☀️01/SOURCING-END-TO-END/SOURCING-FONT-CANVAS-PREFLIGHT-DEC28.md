# Sourcing release font and Canvas preflight

The production `frameworkOsViteArtifactPathsV1` contracts resolve the ordinary products root `.cache/b/p/m`. The release font root is `.cache/b/p/m/infinite/release/fonts`. Its `.semio-artifact.json` declares owner `infinite:fonts` and `🔤️guestslim-typst-fonts.bin`, which is present.

The nonempty release Canvas stage trees all have owner manifests and every manifest-listed file present:

- `canvas/release/port-assets/compiler-fonts` (five files), `canvas-fonts` (one), `icon-pack` (one), `emoji-fallback` (one), each owner `canvas:runtime-assets`.
- `canvas/release/guest-assets/compiler-fonts`, `canvas-fonts`, and `icon-pack` (one each), owner `canvas:package-assets`.

These paths are relative to `.cache/b/p/m`. The source contract identifies `semio-framework-canvas:stage-runtime-assets` as the staged-tree producer. None of the observed manifest-listed files was missing, so no recovery command is proposed. Presence and owner strings do not establish content integrity, current-source freshness, or reader custody; the managed Vite artifact reader must still admit and recheck them. No build was run.
