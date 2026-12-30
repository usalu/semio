# Chilled-water validation

The cassette's 7/12 °C rated and 10/14 °C part-load supply/return values describe a cooling circuit correctly. The validator had assumed every hydronic circuit was heating. It now requires strictly increasing operating levels without imposing a temperature direction. The schema and asset stay unchanged, all formerly valid assets remain valid, and rejected unordered rows remain rejected.

The full release-plugin `validateAsset` returns no findings for the cassette. The focused regression passes for both heating and cooling and rejects unordered rows; its water-temperature result agrees with Three.js interpolation. The release build itself was not run here.
