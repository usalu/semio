# Renderer fixture recovery, 1451

The source scan named nine renderer JSON fixtures. Eight were recovered create-only using `recover-r50-json.py` and verified against donor SHA-256 values:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🍔️menu-bar/🔣️.json`: `6ca5309f57e05878295a02a01ea03a6dc50c470801781386ad3c0eb86ab69748`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🟠️catalogue-drop/ownership.json`: `45372bed4bfd5af164d98c47bc5fb1e515da4566555e44eb1c1230fb671992e6`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧫️fixtures/camera-wheel-handoff.json`: `beec1fcd716e52234d61cfeac4c7595f6e3aea19839f5f01e5be3a3d47c8e458`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/active-input.json`: `7d8564f07219fc63ef8eb98213af018311bb843182d74a0da805de77a072f3ed`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧪️tests/clipboard-fallback.json`: `c1b2622c2760ee5198cd3e59a28ebc71b2d126c0b1f310ac420ff6cdfe2e4d00`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🧫️fixtures/⌨️space-tools/🔣️.json`: `c121c3d8e2e43b82f6d035d5aa4cd5f3e4a5aa7ceecd197fc077da34b0eb92be`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🧬️component-preview/🧪️tests/🔬️unit/nested-placement.json`: `08a13688b6ca228e8a88f726219b1d6a8690e0a31881dff1aed6e26d165536cc`

Six recovered fixtures have a donor importer byte-identical to live. For `camera-wheel-handoff.json`, g1-m18 is the only donor found; the importing test differs by additional image-ledger and placeholder tests, not the existing wheel case.

Equal importer hashes did not distinguish competing authored contents:

- `editor-feedback/feedback.json`: g1-m21 `8c127f25f6795c44817880689015b0d46c8d106efe153ad522b82324fab3e5f1`; g1-m11 `4d7b1289d766d67e596398d46ba2c5064d5697619e92d2af21d334b1f085d782`. Both share live importer hash `fd26fd84f8ec666e864528f351fbfcdbfdf0890ddc52251e5affe85bb04d8cfa`, but their service messages conflict with each other and with the current live refusal implementation. Neither was restored.
- `World3dHost/🧪️tests/🧫️fixtures/surface-stack.json` was subsequently restored from g1-m21 SHA-256 `181b2cc270a88f7968c37db46e6fd92874c240a48fae57855b30da899dbd228f`. g1-m01 SHA-256 `b6b3684e96d706d7c972f02f8d913a844d3843d254f5095de826f118bb6da949` has only `invalidRig`; g1-m21 agrees on that sole used field and adds unused `layouts`, `bottom`, `minimum`, `ratio`, `scales` and `resize`. No other live renderer source references this fixture. The World3d component suite is pending host headroom.

Additional g1-m02/07/10/17/20/22 reads found no further candidates. The component-preview focused Bun suite passed 10 tests / 202 assertions (`20261228T145400068Z-64999-z09jd6`). No build was started.

For editor feedback, no independent current neutral expectation was found. The live refusal uses a longer shared-space sentence; both donor expectations differ, and the live fault-sentence table does not map those service codes. Both donor records remain under generated output for review.

A light independent Ajv check confirmed the restored `invalidRig` field (`20261228T145715507Z-73560-mfu0yl`). Three capacity samples remained below admission headroom, so the World3d component suite was not launched; it remains a verification gap.

The remaining editor-feedback case was subsequently reconciled against the shared immediate and delayed service-notice contract. [The service evidence](editor-feedback-service-notices.md) records the current neutral fixture and seven passing DOM cases. All nine renderer fixture paths from the initial scan are now present.
