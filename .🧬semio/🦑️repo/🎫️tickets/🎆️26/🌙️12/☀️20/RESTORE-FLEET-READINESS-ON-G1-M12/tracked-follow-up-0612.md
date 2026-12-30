# Incremental tracked-file observation

Read-only Git status and lstat comparison with selected earlier custody manifests. Metadata equality is not a content hash and live paths may change after this observation. Ignored and untracked paths are outside this report. Source-first custody is not used as a baseline here.

Tracked status paths: 10080. Same captured metadata: 7997. New or changed metadata: 41. Absent: 2042. Non-regular: 0. Changed bytes at observation: 20647790.

- `✏️s/Cargo.lock`: 1600299 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`: 548289 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock`: 552310 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock`: 489130 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`: 629746 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock`: 686794 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock`: 697699 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.lock`: 533930 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock`: 546474 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock`: 777367 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock`: 475112 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`: 731357 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock`: 605447 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock`: 617117 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock`: 433571 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock`: 369167 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔤️fonts/📦️packages/🦀️rust/Cargo.toml`: 6428 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml`: 6371 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust/🦀️.rs`: 4531 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🦀️.rs`: 23624 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock`: 683652 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock`: 726933 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗒️note/🏭️bridge/Cargo.lock`: 449517 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.lock`: 485384 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock`: 801104 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock`: 616903 bytes; earlier selected custody: True.
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock`: 766956 bytes; earlier selected custody: True.
- `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`: 750427 bytes; earlier selected custody: True.
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`: 1848423 bytes; earlier selected custody: True.
- `🌎️hub/Cargo.lock`: 2902014 bytes; earlier selected custody: True.
- `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts`: 68502 bytes; earlier selected custody: True.
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx`: 28077 bytes; earlier selected custody: True.
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`: 48592 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🔣️.json`: 1103 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🟦️.test.ts`: 18771 bytes; earlier selected custody: False.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-clipboard/🟦️.tsx`: 21846 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts`: 9306 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🧪️tests/🟦️.test.ts`: 12827 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx`: 45716 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧾️ink-model/🟦️.ts`: 10127 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️shardclient-reserved-response-settlement/📥️segmented-download-and-multiplexing/🟦️.ts`: 16847 bytes; earlier selected custody: True.

All 41 observed paths were copied to protected same-volume APFS clones outside the checkout under `~/.local/share/semio/replica-recovery/g1-m12-20261227-tracked-follow-up-0612`. The capture read 20,647,790 source bytes with matching source and archive SHA-256 and zero errors. An independent pass verified all archived hashes and private directory permissions. Observation `20261227T061304293Z-93770-qke3dj`, capture `20261227T061331091Z-96190-1506o3`, independent verification `20261227T061338635Z-97271-ruaipu`.
