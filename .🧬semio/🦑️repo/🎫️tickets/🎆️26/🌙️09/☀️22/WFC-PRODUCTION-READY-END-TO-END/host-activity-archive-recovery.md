# Renderer owners and archive recovery

The missing activity and palette owners are implemented against their current callers. The document-switch cover import now resolves to its existing DocumentLibrary owner. The archive split owner was recovered from the canonical pre-split source; measurement computes the encoded size without allocating the archive and the encoder retains its admission limits. Peer searches did not find matching missing split targets.

Repository-relative touched paths:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏳️HostActivity/🟦️.tsx` (new)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/🧮️archive.ts` (new)
- `🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts` (recovered split owner)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx` (new, extracted from the prior authored implementation)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🔸️canvas/🟦️.tsx` (corrected existing owner import)

Focused Vitest run `20261227T051458962Z-33614-zznalb`: 3 tests passed, including accessible progress/action, palette interaction, and archive boundary checks against the independent existing archive writer. Existing saved-state document-size suite `20261227T051519622Z-35688-wvehed`: 9 tests passed. No native build was run. Full distribution linkage remains the release lane’s responsibility.
