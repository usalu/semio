# Hub Cargo fetch manifest audit

The failed `release-after-replay-census-repair.log` reports `cargo fetch --locked --manifest-path /Users/ueli/.l/3f08/c/3476f9040dd5/🌎️hub/Cargo.toml` exiting 101 while resolving the Hub Lowpoly composition's editor dependency. The missing sealed input was Lowpoly editor `🎮️commands/🧬️dispatch/📦️packages/🦀️rust/Cargo.toml`. This is workspace dependency resolution, not evidence that Lowpoly is in the selected Block compilation.

`🐍️hub-manifest-edges.py` follows the Hub workspace's explicit members and recursively examines normal, build, dev, target-specific and inherited workspace path dependencies. Read-only results: the sealed cut has 382 declared members, 4,528 visited manifests and five missing edges; the current live tree has 382 declared members, 4,533 visited and zero missing edges (receipts `20261227T092708862Z-34284-2q1kt5`, `20261227T092708862Z-34285-7vq7wz`). The five missing manifests, all under `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`, are:

| Source relative to Lowpoly subset | Dependency | Missing target relative to Lowpoly subset |
| --- | --- | --- |
| `✏️editor/📦️packages/🦀️rust/Cargo.toml` | `semio-s-artifact-lowpoly-lowpoly-commands-dispatch` | `✏️editor/🎮️commands/🧬️dispatch/📦️packages/🦀️rust/Cargo.toml` |
| `✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml` | `semio-s-artifact-lowpoly-lowpoly-commands-media` | `✏️editor/🎮️commands/📤️media/📦️packages/🦀️rust/Cargo.toml` |
| same commands manifest | `semio-s-artifact-lowpoly-lowpoly-commands-paint` | `✏️editor/🎮️commands/🖌️paint/📦️packages/🦀️rust/Cargo.toml` |
| `🧬️schema/🧬️mutations/🧊️objects/📦️packages/🦀️rust/Cargo.toml` | `semio-s-artifact-lowpoly-lowpoly-mut-groups` | `🧬️schema/🧬️mutations/👥️groups/📦️packages/🦀️rust/Cargo.toml` |
| `🧬️schema/🧬️mutations/🎨️paint/📦️packages/🦀️rust/Cargo.toml` | `semio-s-artifact-lowpoly-lowpoly-mut-paint-content` | `🧬️schema/🧬️mutations/🖌️paint-content/📦️packages/🦀️rust/Cargo.toml` |

These are statically reachable from the workspace members used by the failed root `cargo fetch`. Cargo stopped at the first one; the scan does not run Cargo, prove the remaining four would be its next errors, or explore dependencies hidden behind missing manifests in the old cut. Current live presence is time-sensitive and is not an authenticated peer or proof of a new source capture. No build, source edit, restore or snapshot mutation was performed.

## Fresh draft checklist

The focused `🐍️lowpoly-draft-check.py` compared the five live manifest bytes and every explicit source target to repo-owned draft `.t35407-01bd99a0`. All five manifests and all five library files matched exactly by SHA-256 (`20261227T093017673Z-41069-n7inkv`). Two explicit test sources, groups `🧪️tests/🦀️.rs` and paint-content `🧪️tests/🦀️.rs`, were absent in both live and draft; their manifests remain present. The draft's Hub lock matched the live Hub lock at that read, SHA-256 `3ad7f640e32e99723719281f016cd21c6e1df1708727a9a8efcdee33e8380fb3`. This is a draft being populated, not a finalized source-cut guarantee.

A tiny no-dependency fixture with a nonexistent explicit test target and an isolated `[workspace]` passed the pinned Cargo's `metadata --offline --locked --no-deps` (`20261227T093049740Z-42406-aa42if`), which listed the missing source path. This does not establish `cargo fetch` behavior. A separately managed toy fetch waited for a large Cargo capacity reservation and was cancelled before it ran. The coordinator then authorized an isolated light-Python subprocess diagnostic, but the inherited enforced compiler wrapper refused before Cargo resolution because that subprocess had no authenticated ingress (`20261227T093135874Z-44984-ks0z2i`); the wrapper was preserved and the toy fetch was not retried. The production locked Hub fetch is the remaining proof of its own prerequisites.

The fresh raw log reported the **live** Hub lock current before draft capture. At the latest observed draft settlement, the draft root lock had refreshed, but no draft Hub lock result had yet appeared. Other workspace lock refreshes reported missing offline registry crates; those reports alone do not prove a selected Hub or Block failure. The exact draft Hub outcome must be read from its own log line.

The draft subsequently sealed as `a980096e42f8` (full digest `a980096e42f8f41f496262e6082131a9267a85501ec6dbc77c7094183fba8cbd`). A second byte comparison against this finalized cut again matched all five manifests and all five library sources to live; the two test paths remained absent in both, and Hub lock remained identical at the digest above (`20261227T093450451Z-52401-ktplks`). The settlement log did not emit an explicit draft Hub refresh/result line before sealing, so byte equality with the previously settled live lock is useful evidence but not a successful locked fetch against the final cut. The final production fetch remains pending observation.
