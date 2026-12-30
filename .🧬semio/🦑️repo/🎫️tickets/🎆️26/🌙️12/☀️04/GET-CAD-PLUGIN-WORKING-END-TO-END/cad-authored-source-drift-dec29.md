# CAD authored release source drift, December 29

The retained managed cut `/Users/ueli/.l/3f08/c/f6c87c771917` and the live worktree have identical authored CAD product sources in the audited scope. The audit compared relative file rosters and SHA-256 content bytes in both directions. It covered Rust, WIT, TypeScript, JavaScript, CSS, manifests, schemas, and Cargo locks. It excluded test trees, fixtures, caches, symlinked dependency trees, and generated output.

| Source root | Matching files | Roster and content digest |
| --- | ---: | --- |
| `✏️s/🔌️plugins/📐️cad`, including AEC Building, AEC Building Energy, AEC Building Structure, and Spatial Shape | 1,015 | `d9352b1dcd497cf520079682161fe13fdd67c8e8491127e3e9d1258b72c95b74` |
| `🌎️hub/🧩️compositions/📐️cad` | 12 | `da165f0e91514fad2e819b6ffff687e4dec364780abcec8d7047e1b9b1a8bc49` |

All four extension workspace `Cargo.lock` files are byte-identical. Their component lock graphs contain 700 records for Building and 592 each for Energy, Structure, and Shape. The Hub CAD component uses `🌎️hub/Cargo.lock`. All 1,162 records reachable from `semio-hub-cad-component` in that lock are structurally identical.

- [Hub Cargo.toml](../../../../../../../🌎️hub/Cargo.toml) removes 14 Norm workspace members and eight Norm dependency declarations. Those are the only workspace field changes.
- [Hub Cargo.lock](../../../../../../../🌎️hub/Cargo.lock) removes the 14 Norm rows and updates shared workspace rows for Block 5D and Puzzle 2D/5D. All of these differences are outside the CAD component's lock graph. The original managed whole-lock identity still applies to the registered candidate.
- [Shared application Cargo.lock](../../../../../../../✏️s/Cargo.lock) has separate workspace changes. Its CAD inference row now drops `serde_json`. The pinned and live Hub locks already have that exact inference row without `serde_json`, and the four separately pinned extension locks match. The shared application lock is outside the five release lock identities.

The comparison found no newer authored CAD product delta requiring a refreshed release cut. This check covers the named CAD owners and package lock graphs. It does not certify unrelated shared renderer and framework source across the whole repository. No build, staging change, or snapshot renewal ran.

Receipts `20261229T204948892Z-26905-h3ti62` (file comparison), `20261229T205005798Z-27837-q2dzzk` (component lock graphs), `20261229T205023094Z-28964-rwwlac` (workspace drift), and `20261229T205036763Z-29867-cr9wh6` (recheck and digests).
