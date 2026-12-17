# Play held build exact source assertion

The build source at `source-bf30dda1` uses the repository build snapshot protocol: its receipt and manifest are adjacent to the source directory. The checkout snapshot protocol instead requires its own in-root receipt and rows, so it cannot authorize that source directory.

`assertPublishedHeldBuildSourcesV1` in the Play release source module binds the current Original through `snapshotPlanRootsV1` and `snapshotReadHeldV1`, verifies the original and held roots, and applies the existing physical provenance check to every published source digest and recorded absence in that held root. Existing live-source and checkout-intersection readers are unchanged. The caller must remain within the Original that holds the build source.

The focused Bun source test first failed for the missing function (run `20261213T190153154Z-21192-ogv50z`), then passed all five cases (run `20261213T190210699Z-21382-y24x5m`), including mismatched original, changed and missing file, appeared absence, and missing authority. Node crypto independently supplies the fixture content digest. No browser, build, or held source was changed or run.
