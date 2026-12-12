# Worker sync, dirty paths against the fleet head, 2026-12-11 23:30

Read with `worker-sync-final-2026-12-11.md`. Audit of g1-m05: every shared file with mtime since 2026-12-11 00:00 (local) whose content differs from the state row (354,700 files walked). "True head" is the newest event of the path in the store journals excluding the puts g1-m05 itself published after its retirement (hlc 1797010464474, those are refused by receivers and only the local manifest shows them as head). Times are UTC.

## Verdicts

| Class | Paths | Action |
|---|---|---|
| local content is a genuine newer edit (mtime later than the true head by more than the 120 s slack, edited on the head that was applied) | 80 | kept; publishes as an ordinary edit once the retirement is lifted |
| local content equals the true head | 13 | nothing to publish (9 of them were replaced by the fleet version in this audit, see below) |
| local older than or concurrent with a newer fleet head | 1 | head not yet followed (50 s apart, inside the slack); the apply merges or holds it, retired daemon publishes nothing for it |
| new path, no head and no tombstone anywhere in the store | 53 | cannot overwrite anything; 53 of these were still unpublished at 23:30, the earlier 4,800 were published as first puts while retired |

## Replaced by the fleet version (stale content would have won)

Local copies are in `C:\t\sync-backup-2026-12-11\agent10\<path>` (nine files) and `...\agent10\pre-drain-replaced\<path>` (two files the apply replaced from `.cache/f/lost`).

| Path | Fleet head taken | Local content saved |
|---|---|---|
| 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🪟️surfaces/🦀️.rs | 1797015558092-000000-g1-server | agent10 |
| 🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs | 1797015553327-000000-g1-server | agent10 |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh | 1797003166287-000000-g1-server | agent10 |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/README.md | 1797013942721-000000-g1-server | agent10 |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1 | 1796991619208-000021-g1-server | agent10 |
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CRASH-DURABLE-SHARED-WORKTREE-REPLICA-APPLIES/post-crash-convergence-2026-12-11.md | 1796989240483-000000-g1-server | agent10 |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧫️fixtures/🪨️loose-drain.json | 1797019636097-000000-g1-server | agent10 |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json | 1797019799045-000000-g1-server | agent10 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs | 1797019781485-000000-g1-server | agent10 |

## Genuine newer edits (kept)

| Path | local mtime | true head hlc | head origin |
|---|---|---|---|
| .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/checks-core.mjs | 12-11 17:40 | 12-11 15:57 | g1-m05 |
| Cargo.lock | 12-11 22:02 | 12-11 21:58 | g1-server |
| ✏️s/🔌️plugins/🏗️fem/Cargo.lock | 12-11 20:32 | 12-11 13:51 | g1-m02 |
| ✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🦀️.rs | 12-11 20:27 | 12-11 13:00 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/🔣️results-animation/🔗️.graphql | 12-11 20:27 | 12-11 09:38 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/🔣️results-animation/🔣️.json | 12-11 20:27 | 12-11 09:38 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/🔣️results-animation/🛰️.proto | 12-11 20:27 | 12-11 09:38 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/🔣️results-animation/🟦️.ts | 12-11 20:27 | 12-11 09:38 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/🔣️results-animation/🦀️.rs | 12-11 20:27 | 12-11 09:38 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/📦️packages/🟦️typescript/⚙️engine/🖥️app-surface/🧬️schema/🔣️results-animation/🟦️.ts | 12-11 20:27 | 12-11 09:39 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock | 12-11 22:00 | 12-11 17:27 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎛️play-app-editor/🦀️.rs | 12-11 20:31 | 12-11 15:38 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🦀️.rs | 12-11 21:13 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:38 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧪️tests/🧫️fixtures/🔬️contract/🪪️document-contract/🔣️.json | 12-11 20:28 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🔗️.graphql | 12-11 20:27 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🔣️.json | 12-11 20:27 | 12-11 13:51 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🛰️.proto | 12-11 20:27 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🟦️.ts | 12-11 20:27 | 12-11 11:16 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🦀️.rs | 12-11 20:27 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🧪️tests/🪪️document-contract/🟦️.ts | 12-11 20:28 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🦀️.rs | 12-11 20:31 | 12-11 13:52 | g1-server |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:36 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🦀️.rs | 12-11 20:28 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:36 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🧫️fixtures/⏱️playback-clock/✅️set/📸️snapshot/➡️after/🔣️.json | 12-11 20:28 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🧫️fixtures/⏱️playback-clock/✅️set/🔺️diff/🔣️.json | 12-11 20:28 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🧫️fixtures/⏱️playback-clock/✅️set/🦠️mutation/🔣️.json | 12-11 20:28 | 12-11 13:51 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🧫️fixtures/🧫️clock/🔣️.json | 12-11 20:28 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧪️tests/🧫️fixtures/🧫️codec/🔣️.json | 12-11 20:28 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧬️schema/🔗️.graphql | 12-11 20:28 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧬️schema/🔣️.json | 12-11 20:28 | 12-11 13:51 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧬️schema/🛰️.proto | 12-11 20:28 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧬️schema/🟦️.ts | 12-11 20:28 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧬️schema/🦀️.rs | 12-11 20:28 | 12-11 10:35 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧬️schema/🧬️mutations/⏱️playback-clock/🧪️tests/⚖️law/🦀️.rs | 12-11 20:36 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🫧️transient/🧬️schema/🧬️mutations/⏱️playback-clock/🧬️schema/🔣️.json | 12-11 20:28 | 12-11 11:04 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏯️set-result-animation/🦀️.rs | 12-11 20:30 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏯️set-result-animation/🧪️tests/🔬️unit/🦀️.rs | 12-11 21:59 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏱️result-animation-tick/🦀️.rs | 12-11 20:30 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏱️result-animation-tick/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:34 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🖱️canvas-pointer-down/🧪️tests/🔬️unit/🦀️.rs | 12-11 15:37 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/📊️results/🦀️.rs | 12-11 20:31 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/📊️results/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:37 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/🖱️canvas-gesture/🦀️.rs | 12-11 20:20 | 12-11 15:37 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/🖱️canvas-gesture/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:20 | 12-11 15:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/🧭️gumball/🧪️tests/🔬️unit/🦀️.rs | 12-11 15:40 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/⏱️command-cost/🦀️.rs | 12-11 22:00 | 12-11 16:57 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/⚖️declared-verbs/🦀️.rs | 12-11 21:59 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧾️retained-command-contracts-and-work/🦀️.rs | 12-11 20:30 | 12-11 11:14 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/📦️packages/🦀️rust/🧪️tests/🧫️fixtures/⚖️verification-laws/🔣️.json | 12-11 20:38 | 12-11 02:24 | g1-server |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🦀️.rs | 12-11 20:29 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:38 | 12-11 10:43 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧪️tests/🧫️fixtures/🔬️contract/🪪️document-contract/🔣️.json | 12-11 20:28 | 12-11 13:57 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🔗️.graphql | 12-11 20:27 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🔣️.json | 12-11 20:27 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🛰️.proto | 12-11 20:27 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🟦️.ts | 12-11 20:27 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🦀️.rs | 12-11 20:27 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🎚️config/🧬️schema/🧪️tests/🪪️document-contract/🟦️.ts | 12-11 20:28 | 12-11 10:43 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🦀️.rs | 12-11 20:31 | 12-11 10:34 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🧪️tests/🎵️mode-wiring/🦀️.rs | 12-11 20:36 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:36 | 12-11 10:42 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️model/🎚️config/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:17 | 12-11 14:44 | g1-server |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏯️set-result-animation/🦀️.rs | 12-11 20:30 | 12-11 10:34 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏯️set-result-animation/🧪️tests/🔬️unit/🦀️.rs | 12-11 21:59 | 12-11 10:34 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/⏱️result-animation-tick/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:35 | 12-11 10:34 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/📊️results/🦀️.rs | 12-11 20:31 | 12-11 10:34 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/📊️results/🧪️tests/🔬️unit/🦀️.rs | 12-11 20:37 | 12-11 10:34 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🖥️play-app/🦀️.rs | 12-11 20:31 | 12-11 15:57 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🗃️retained-commands/🦀️.rs | 12-11 20:30 | 12-11 09:50 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/⚖️declared-verbs/🦀️.rs | 12-11 21:59 | 12-11 10:34 | g1-m05 |
| ✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🔁️live-cleanup/🦀️.rs | 12-11 19:51 | 12-11 10:34 | g1-m05 |
| 🌎️hub/Cargo.lock | 12-11 20:44 | 12-11 15:13 | g1-m05 |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🛬️follow/🦀️.rs | 12-11 21:13 | 12-11 20:45 | g1-server |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/🦀️.rs | 12-11 21:13 | 12-11 20:50 | g1-server |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️conflicts/🟦️.ts | 12-11 21:02 | 12-11 07:09 | g1-server |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️conflicts/🧪️tests/🟦️.ts | 12-11 21:02 | 12-11 07:09 | g1-server |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts | 12-11 21:12 | 12-11 20:45 | g1-server |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🏷️apply-class.ts | 12-11 17:26 | 12-11 17:16 | g1-server |

## Concurrent edit, head not yet followed

- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts: local 12-11 22:25, fleet head 12-11 22:26 (g1-server).
