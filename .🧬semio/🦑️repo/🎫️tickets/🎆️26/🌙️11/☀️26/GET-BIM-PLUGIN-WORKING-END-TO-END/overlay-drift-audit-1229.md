# Overlay drift audit

Read-only hash comparison of 13,196 manifest entries against current live and NEXT, and 85 hand-carried live snapshots. Manifest hashes are SHA-256 prefixes; snapshot hashes are full SHA-256. Counts are input drift since capture, distinct from the 2,960 planned overlay/live differences. Scope excludes paths absent from the manifest and snapshot.

The overlay predates final NEXT edits: 17 entries drifted (16 BIM, 1 framework). The merged kit and resolved gestures, gesture test, and window require re-merging/re-resolution; straightforward take-next entries still require re-evaluation against current live. Do not copy the existing overlay as final.

## NEXT input drift

- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs` — take-next; captured `1997d047c50047c6`, current `d220be9474fc0b8a`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/🦀️.rs` — take-next; captured `0b7046fd79431ae4`, current `c40383d51022f0ed`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/📏️display/🧪️tests/🔣️fixtures/composite.json` — only-next; captured `7d1f050286a6d06e`, current `db724f0ce3fbfdcb`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` — take-next; captured `ef6e0bdab45bb23d`, current `5b4efd1539f04c5d`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs` — merged; captured `7958f11df8447540`, current `ec7ba9755eb3704b`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🦀️.rs` — resolved; captured `12e7cea97fb04381`, current `f931dffbe0149b59`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs` — take-next-adopted; captured `c541c74d4cde0dc2`, current `d5349cfc77dba1f9`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🧷️app/🦀️.rs` — resolved; captured `65b9b62147d77ef6`, current `4f882e6efd8c2b82`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📄️natural-file/🧪️tests/🔬️unit/🦀️.rs` — take-next; captured `a559aaaa62202605`, current `8b1e9efc8c365ee9`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🌿️gbxml/📐️geometry/🦀️.rs` — take-next; captured `da81a135c82f27c2`, current `1e8e2af75b28c4cb`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏗️frame/🦀️.rs` — take-next; captured `203e9a1737351da2`, current `f62d29d5a8305d41`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌡️energy-envelope/🦀️.rs` — take-next-absorbed; captured `5eb56f988f251ffe`, current `7263a70b90015419`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌡️energy-envelope/🧪️tests/🔬️unit/🦀️.rs` — take-next; captured `6320166637d90f94`, current `0e5c0782cf4ffea7`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/📡️session/🧪️tests/🔬️unit/🦀️.rs` — take-next-absorbed; captured `6fdc49e7283730e4`, current `5104b5d270c794e6`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📐️large-models/🏘️street/🦀️.rs` — only-next; captured `5b04898a749d4ee3`, current `35b4681fb15748b2`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📐️large-models/🦀️.rs` — only-next; captured `d2628252b6eefe91`, current `2f391a57df4240ea`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs` — resolved; captured `8d5188625eae508c`, current `16046f5a0e8f7835`.

## Live manifest input drift

- `🌎️hub/Cargo.lock` — resolved; captured `6f8d85f3c95f3b20`, current `f7a79ad957db57fa`. Retain current live changes and regenerate/merge the lock against the final dependency graph; do not overwrite with captured lock.

## Hand-carried live snapshot drift

Four of 85 snapshots drifted, all framework. Preserve current live and rebase/re-evaluate the corresponding carried change; the owner-fix trait must not overwrite live without verifying the current hook.

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` — captured `bb1b94d606ef9f28`, current `d0283eca7b14e6b2`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx` — captured `a68d1abbf4d3ea82`, current `9446ef52060557ff`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🟦️.ts` — captured `2576b1d48147b29c`, current `a62d2183d7b32d6f`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` — captured `e7f89ed8171e3572`, current `57035e03cf116495`.

The overlay and live may continue to change concurrently; recheck hashes immediately before any application. This audit did not rebuild, compile, or establish semantic equivalence.
