# Incremental tracked-file observation

Read-only Git status and lstat comparison with selected earlier custody manifests. Metadata equality is not a content hash and live paths may change after this observation. Ignored and untracked paths are outside this report. Source-first custody is not used as a baseline here.

Tracked status paths: 10087. Same captured metadata: 8037. New or changed metadata: 8. Absent: 2042. Non-regular: 0. Changed bytes at observation: 4122013.

- `.🧬semio/🦑️repo/🚧️blockers/g1-m12.jsonl`: 4000386 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/🟦️.ts`: 28088 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🟦️.ts`: 24948 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🟦️.tsx`: 45818 bytes; earlier selected custody: True.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts`: 13432 bytes; earlier selected custody: False.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🟦️.ts`: 2840 bytes; earlier selected custody: False.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🧪️tests/🔣️.json`: 205 bytes; earlier selected custody: False.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🧪️tests/🟦️.ts`: 6296 bytes; earlier selected custody: False.

All eight selected files were captured in `~/.local/share/semio/replica-recovery/g1-m12-20261227-tracked-follow-up-0818`. Independent readback verified all eight SHA-256 values against the capture receipts and 4,122,013 bytes across private directories. Runs `20261227T081851087Z-8448-ku0miu` and `20261227T081918534Z-10140-v21q80`.
