# Yanked pin-project-lite 0.2.17 (2026-12-07)

## Cause
Upstream yank, not local corruption. The offline sparse index (`.cache/b/r/m/cargo/home/registry/index/index.crates.io-*/.cache/pi/n-/pin-project-lite`, refreshed 03:53 today) marks 0.2.15, 0.2.16, 0.2.17 and 0.2.18 as `yanked:true`. Only 0.2.19 (published 2026-12-02) is not yanked. The 0.2.16 fallback named in the brief is therefore also yanked; 0.2.19 is the only valid target. No index repair needed (there is no `repo dependencies` verb for Cargo; `dependencies lock|sync` is the npm owner).

## Fix
- `repo cargo ... -- update pin-project-lite --precise 0.2.19 --offline` works (the `-p` form is refused by the gate: "Unknown current repository Cargo package"). It rewrites exactly the version and checksum lines of the package. Each call costs about 1 minute (source snapshot), so the identical two-line change was applied to the other locks with a script that edits only when the old version and checksum are present (0.2.19 checksum `f120c8d5...480ffe`).
- 185 non-ticket Cargo.lock files now pin 0.2.19 (1 via cargo, 184 via script); none pin 0.2.17 any more. The 0.2.19 crate has no runtime dependencies, so no lock structure changes.
- Fetched `pin-project-lite-0.2.19.crate` into the shared registry cache with `repo cargo ... -- fetch --locked` (jcoprobe guest workspace), so locked builds find it.
- Not touched: about 77 Cargo.lock probes under `.🧬semio/🦑️repo/🎫️tickets/` still pin 0.2.17 (they only matter if regenerated; the same script, fed those paths, fixes them).

## Verification
Removed the jcoprobe guest lock (`🧰️framework/🛍️products/💻️os/🧪️testing/🧩️jcoprobe/👽️guest/📦️packages/🦀️rust`) and ran `repo cargo -- generate-lockfile --offline`: it resolved ("Locking 46 packages") without the yank error. The repo gate does not write a newly created lock back to the live tree, so I restored the lock (0.2.19) from the pre-removal copy. `metadata --locked --offline` accepts the lock, then stops on an unrelated crate missing from the offline cache (`syn 3.0.3`, not fetched yet).

## Caveats
- Yank of 0.2.18/0.2.19 follow-ups may recur on any index refresh; a locked `fetch` per owner keeps the cache populated.
- Other fresh resolves may hit further yanked or missing crates; `syn 3.0.3` needs a `fetch` while online.
