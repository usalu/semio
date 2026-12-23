# 📏️ Edit limits: what the host tells the guest (P4, 2026-12-23)

Patch: `local-edit-limit.patch` (25 files, against live; applies also on top of the overlay and every tile-switch patch).
**No Rust was compiled.** `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`.

## Contract (mine)

`semio_os_store_backbone::DocumentEditLimits { maximum_edit_bytes, maximum_sent_edit_bytes: Option<usize> }`, read with
`Backbones::edit_limits()`. `None` for the whole value: no host told anything. `maximum_sent_edit_bytes = None`: the
document does not send. Wire: `maximumEditBytes`, `maximumSentEditBytes` on the bind command; schema, Rust and TypeScript.

| Host | Sends when |
| --- | --- |
| React shell, browser store worker | a binding is `hub` or `ephemeralShared` |
| wgpu shell (native and browser) | a binding is `Hub`; the space index always |
| MCP | the server is hub-bound |

The rule, its call sites, the message and the refusal belong to raster-content.

## What is still needed for a folder import to work (raster-content's files)

- `M/🏪️store/🧵️operation-wire/📤️edit/👁️.rs:34` caps every published operation at 262,144 for any attached backbone.
- `M/🔌️plugin/…/📬️typed-operation-unit/🦀️.rs:496` caps `sync_bounded` operations at 258,048 in every document.

Until both use `edit_limits()`, the new import law below fails in the folder case.

## Which documents have a backbone (read, not run)

Every opened document: React (`…/🔸️open-document/🟦️.ts:186`, hub documents through the identity ports), the browser
store worker's program, the wgpu shell (`📎️sync-attach-and-open`), MCP. So local, folder and shared documents alike; only
in-memory test stores have none. "Attached" does not mean "shared".

## Which edits are hit on the typed-command route (read, not run)

Only the forward operation is encoded there (`⚙️engine/🧳️bundle/🦀️.rs:395`).

| Edit | Operation carries | Over 262,144 bytes |
| --- | --- | --- |
| import, drop, paste, resize image, transform selection, flatten, mask from selection, text and shape rasterising | the pixels (`AddLayerAsset`) | above about 64,500 pixels |
| brush, fill, filter, gradient, retouch | parameters | only with a very long stroke or selection (`sync.edit-too-large`) |
| crop | a rectangle | no |

What the person sees today for the first row: "mutation inverse refused: original causal field exceeds its authored
backbone bound" (code `module.vcs`, English only). The raster warning "stays on this device and will not sync"
(`📏️image-storage`) also appears in folder documents, where it says nothing true.

## Largest edit that really works

Not measured. By reading the byte limits only:

- `IMAGE_BYTES_BUDGET` is 62,914,560 stored (base64) bytes, so **47,185,920 raw bytes, 11.8 MP**, for all images together.
  **A 12 MP photo (48,000,000 raw, 64,000,000 stored) is refused** with `raster.image.too-large`, before any edit limit.
- The canonical edit limit (64 MiB, pixels as base64) would take about 12.5 MP; the message limit 64 MiB takes it raw.
- Guest memory is 512 MiB (refusal from 85 %). The pixels are held several times during publication (image, operation,
  message, channel, effect, stored text); the number of copies, the turns and the fuel were **not** measured. Do not claim
  12 MP before a release run of the import law at 45 MB with its peak memory.

For 12 MP: the tile switch (pixels as blobs, the edit holds the reference). Raising the budget alone would need a larger
archive (80 MiB now) and the memory measurement.

## Tests

- `M/🔌️plugin/📡️backbone/🔗️binding/🧪️tests/📏️edit-limits/🟦️.ts`: 2 pass (hosts' rule, control bytes, schema with Ajv,
  0.2, 1, 10, 45 MB against both limits). Fixture `🧫️fixtures/📏️edit-limits.json`.
- Rust, not compiled: the binding unit law over the same fixture; `raster-editor-mounted-tests`
  `📏️folder-import` imports 0.2, 1, 10 and 45 MB into a folder and into a shared document.
- Document port control turn 9 pass, as on live.

## Seen on the way

- `🎠️kernel/🧪️tests/🧪️framework-notices/🟦️.ts` fails on live: five labels are not in its fixture.
