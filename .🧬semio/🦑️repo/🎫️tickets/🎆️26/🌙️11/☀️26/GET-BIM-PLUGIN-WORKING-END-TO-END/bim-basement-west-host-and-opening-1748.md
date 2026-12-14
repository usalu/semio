# House straight basement walls and the West opening obligation

Checkpoint at 17:48 UTC on 12 December 2026.

The private candidate `house-bcf-basement-west-full-host` has inventory SHA-256 `30ff99b308116ab2f98be9ce738f698850e4c9d0ac0afe1fb0afcd9273933c2f`. It composes 144 paths and two guarded modules. The audit parsed 129 Rust files and found zero unconditional method collisions. Runs `20261212T174619447Z-59445-6jvksf` and `20261212T174619447Z-59444-6y82wi`. The current Rust changes and their fixtures still need compilation and execution.

## What changed

- The straight-wall owner now reuses one implementation for all six consecutive basement wall ordinals 5 through 10. Wall 5 requires the actual Bay material receipt, and each later wall requires the actual typed material receipt from the immediately preceding ordinal. Writer-wide source checks allow reuse of geometry emitted by earlier walls. The fixture walks profile, extrusion, axis, product and material from #616 through #686, checks denial and replay, and retires the newest owner before its predecessors.
- The owner now advances the axis through its explicit settled phase after writer commit. A denied replay returns directly. The carrier's terminal checks also now use the actual retained swept-wall collection instead of a stale field name.
- The West source proof retains the completed opening inventory with the original host profile. Its fixture expects one hosted opening on ordinal 10 and zero on the earlier five walls. West's full host is #685 with extrusion #680. Its later opening is #1065, the void relation #1066, the window #1076 and the fill relation #1077. The retained inventory is source evidence for these future operations. The cold void and fill receivers and the final-output check for their completion are still open. [West obligation and writer source map](west-opening-obligation-map.md)
- The shape replay has a combined bound for its axis and shape verification. Separate work-only quotes for completed product and material phases are staged privately. The incomplete donors still need a phase-aware budget that accounts for their retained-item and allocation transitions. [Work quote boundary](ifc-swept-completed-replay-quotes.md)

## Independent checks

- Pinned IfcOpenShell 0.8.4.post1 checked both historical captures for ordinals 5 through 9. It verified all original profile/axis point IDs, storey and body receipts, product and authored layer type, including the Spine's different layer set and .125 offset. The checks rejected 90 mutations total. Run `20261212T174312147Z-56951-gntps0`. Oracle SHA-256 `8425b4a353551ca5f473f08bb31ce1202cc9aa2eefd44fffbcaf5e8ef143f0ca`, vectors SHA-256 `6e3b3837b56463eeed02e65d507b35592a991ad67b6149a317b43f8fa069ddec`. [Portable vectors](ifc-house-straight-basement-vectors.json)
- The West outline and axis both reuse earlier point rows in each historical capture. The checker rejected an outline reorder and an equal-coordinate replacement with a different point identity in each capture. Run `20261212T174555981Z-59261-sgns8v`. [West geometry oracle](ifc-house-basement-west-reuse-oracle.py)
- The West opening oracle checked the actual host, void and window object references, placement ancestry, independent void dimensions and fill chronology in both historical captures. It rejected four mutations per capture, including redirecting the void to a different host and substituting the void depth for the host extrusion. Run `20261212T174708087Z-59929-bmzngi`. Oracle SHA-256 `319537ca3b3899c5851dc382842a3511982c84cd26bf6c8208257c988ce8fdae`, vectors SHA-256 `6dccd7862979df7b57b64f56098d0b6465567cd088884110bcfe808b3666ebf0`. [West void and fill vectors](ifc-house-west-void-fill-vectors.json)

## Remaining route

Ground Bay through #707 follows the West host. It needs a separately retained three-opening inventory, the typed Ground storey, and same-writer reuse of curved geometry and the circle placement. The source and lower writer are being advanced independently. The rest of the cold graph, its output and controlled retirement, and the production IFC route remain open. [Next source rows](after-spine-house-map.md)

Fresh hosted House and its six downloads, Office, edited Demo persistence and camera, freshly paired BCF-to-actual-IFC GUID selection, registered Stdio, native WGPU House navigation and reopen, and complete funded cold House remain required. The resource constraints and the current acceptance scope are recorded separately. [Progress and development speed](bim-progress-and-development-speed-1732.md)

## Build admission and preservation

The 17:47 fleet probe reported zero ready workers, one working, nine silent, eight offline and one absent. Its worker reader timed out and the scheduler returned HTTP 401. The local origin remains retired, with 3.60 GB free at 17:48 against the 14.50 GB build floor. Both historical CAS hold records were directly verified under the live owned process in run `20261212T174805261Z-60852-d28656`. This checkpoint changed only private stages and ticket verification inputs. No build was admitted. [Fleet checkpoint](fleet-capacity-1747.md)
