# STL geometry exchange

Acoustic and the stock STL artifact now have two one-hop native conversion entries, both declared lossy. The registered dialects are `s.acoustic.room@1/*` and `s.stdio.stl@ascii/*`. These entries operate on the artifacts' native Packs, reusing Stdio's STL codec.

Import accepts an axis-aligned rectangular envelope made of twelve corner triangles, two per face. It checks all six faces and both valid face diagonals, without relying on STL normals or winding. Coordinates are interpreted as metres with Z up. The new Acoustic room is placed at its local origin and initialized with default acoustic parameters, one source and one listener. Arbitrary meshes, openings, rotated envelopes, non-corner tessellation and invalid dimensions are refused. Export produces twelve outward-facing STL triangles in metres with Z up. The exported envelope carries no source, listener or acoustic settings.

## Verification

- The shared fixture checks dimensions, topology, translation, missing and duplicate faces, invalid diagonals, non-finite coordinates and exact generated triangles through the Rust adapter. One standalone Rust fixture test passed (`20261231T162133612Z-4748-fwwid3`). [Fixture runner](room-shell-oracle.mjs)
- Three.js independently agrees with the fixture's box dimensions, total surface area and outward triangle normals (`20261231T162042051Z-2828-0982sq`).
- Five affected Rust modules passed syntax parsing (`20261231T162113874Z-4030-598rg6`). The Hub workspace audit resolved all 397 members and found the new STL dependency in the Acoustic lock entry (`20261231T161946269Z-261-rq0aeo`).
- The authored Hub test registers both edges, uses the native routing and execution APIs to transfer actual snapshot Packs, compares translated round-trip room dimensions, and rejects an open mesh. That linked test and the live editor remain unverified. Local compilation run `20261231T160903014Z-66329-kt9cu6` remains in managed memory admission. The browser build has no changes in this iteration.
